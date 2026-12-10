//! Exact private-matchup structure only; no boards, payoffs or strategy abstraction.
//! All 2,652 strategic information sets and original chance weights remain unchanged.

use crate::{cards::Card, chance::PrivateDeal, combos::Combo, game::Position};
use std::{
    fmt,
    time::{Duration, Instant},
};

/// Failure never publishes a partial structural result or automatically retries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructuralError {
    InvalidLimits,
    TransformationCapacity,
    Deadline,
    MemoryCapacity,
    TraversalCapacity,
    Allocation,
    Invariant(&'static str),
}

/// How requested hands relate to the stored canonical pair. No payoff arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchupOrientation {
    Preserved,
    Exchanged,
}

/// Canonical four-card identity; key is derived ordering, not a wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanonicalMatchup(PrivateDeal);
impl CanonicalMatchup {
    pub fn tuple(self) -> [u8; 4] {
        tuple(self.0)
    }
    pub fn key(self) -> u32 {
        deal_key(self.0) as u32
    }
    pub fn deal(self) -> PrivateDeal {
        self.0
    }
}

/// Immutable association retaining the original requested SB/BB order.
#[derive(Debug, Clone, Copy)]
pub struct CanonicalMapping {
    original: PrivateDeal,
    canonical: CanonicalMatchup,
    orientation: MatchupOrientation,
    self_reversing: bool,
    orbit_size: usize,
}
impl CanonicalMapping {
    pub fn new(deal: PrivateDeal, budget: &mut StructuralBudget) -> Result<Self, StructuralError> {
        Ok(MatchupOrbit::new(deal, budget)?.mapping())
    }
    pub fn original(self) -> PrivateDeal {
        self.original
    }
    pub fn canonical(self) -> CanonicalMatchup {
        self.canonical
    }
    pub fn orientation(self) -> MatchupOrientation {
        self.orientation
    }
    pub fn orbit_size(self) -> usize {
        self.orbit_size
    }
    /// Future complete outcome records must have W=L. This does not determine T.
    pub fn is_self_reversing(self) -> bool {
        self.self_reversing
    }
}

/// Sorted unique compatible ordered deals, stored without heap allocation.
#[derive(Debug)]
pub struct MatchupOrbit {
    members: [PrivateDeal; 48],
    len: usize,
    suit_len: usize,
    mapping: CanonicalMapping,
}
// Both fixed arrays, result/copy scratch and explicit scalar bookkeeping.
const ORBIT_WORKING_BYTES: usize =
    4 * std::mem::size_of::<MatchupOrbit>() + std::mem::size_of::<[PrivateDeal; 24]>() + 4096;
impl MatchupOrbit {
    /// At most 48 charged group applications; partial results never escape.
    pub fn new(deal: PrivateDeal, budget: &mut StructuralBudget) -> Result<Self, StructuralError> {
        budget.scoped(ORBIT_WORKING_BYTES, |budget| Self::build(deal, budget))
    }
    fn build(deal: PrivateDeal, budget: &mut StructuralBudget) -> Result<Self, StructuralError> {
        let mut members = [deal; 48];
        let mut suit = [deal; 24];
        let mut minimum = [u8::MAX; 4];
        let mut orientations = 0u8;
        for (i, &permutation) in SuitPermutation::all().iter().enumerate() {
            budget.application()?;
            let image = permutation.deal(deal)?;
            suit[i] = image;
            members[2 * i] = image;
            record_minimum(image, 1, &mut minimum, &mut orientations);
            budget.application()?;
            let reversed = reverse(image)?;
            members[2 * i + 1] = reversed;
            record_minimum(reversed, 2, &mut minimum, &mut orientations);
        }
        let len = deduplicate(&mut members);
        let suit_len = deduplicate(&mut suit);
        let self_reversing = orientations == 3;
        if !matches!(orientations, 1..=3)
            || tuple(members[0]) != minimum
            || !members[..len].contains(&deal)
            || !members[..len].contains(&reverse(deal)?)
            || 48 % len != 0
            || 24 % suit_len != 0
            || len != suit_len * if self_reversing { 1 } else { 2 }
        {
            return Err(StructuralError::Invariant("orbit association"));
        }
        // Each image used PrivateDeal::new; sorting/dedup only copies validated deals.
        let mapping = CanonicalMapping {
            original: deal,
            canonical: CanonicalMatchup(members[0]),
            orientation: if orientations & 1 != 0 {
                MatchupOrientation::Preserved
            } else {
                MatchupOrientation::Exchanged
            },
            self_reversing,
            orbit_size: len,
        };
        budget.check()?;
        Ok(Self {
            members,
            len,
            suit_len,
            mapping,
        })
    }
    pub fn members(&self) -> &[PrivateDeal] {
        &self.members[..self.len]
    }
    pub fn suit_only_size(&self) -> usize {
        self.suit_len
    }
    pub fn mapping(&self) -> CanonicalMapping {
        self.mapping
    }
}
fn tuple(deal: PrivateDeal) -> [u8; 4] {
    let [a, b] = deal.hand(Position::SmallBlindButton).cards();
    let [c, d] = deal.hand(Position::BigBlind).cards();
    [a.id(), b.id(), c.id(), d.id()]
}
fn combo_index(combo: Combo) -> usize {
    let [a, b] = combo.cards().map(|card| usize::from(card.id()));
    // a<=50,b<=51; intermediate <=2650, result <=1325.
    a * (103 - a) / 2 + b - a - 1
}
fn deal_key(deal: PrivateDeal) -> usize {
    combo_index(deal.hand(Position::SmallBlindButton)) * 1326
        + combo_index(deal.hand(Position::BigBlind))
}
fn reverse(deal: PrivateDeal) -> Result<PrivateDeal, StructuralError> {
    PrivateDeal::new(
        deal.hand(Position::BigBlind),
        deal.hand(Position::SmallBlindButton),
    )
    .map_err(|_| StructuralError::Invariant("reverse overlap"))
}
fn record_minimum(
    deal: PrivateDeal,
    orientation: u8,
    minimum: &mut [u8; 4],
    orientations: &mut u8,
) {
    let candidate = tuple(deal);
    if candidate < *minimum {
        *minimum = candidate;
        *orientations = orientation;
    } else if candidate == *minimum {
        *orientations |= orientation;
    }
}
fn deduplicate<const N: usize>(members: &mut [PrivateDeal; N]) -> usize {
    members.sort_unstable_by_key(|&deal| tuple(deal));
    let mut len = 1;
    for read in 1..N {
        if members[read] != members[len - 1] {
            members[len] = members[read];
            len += 1;
        }
    }
    len
}
impl fmt::Display for StructuralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "structural symmetry: {self:?}")
    }
}
impl std::error::Error for StructuralError {}

/// Cumulative work, retained by the caller on both success and failure.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StructuralUsage {
    pub transformations: u64,
    pub compatible_visits: u64,
    pub address_checks: u64,
    pub covered_deals: u64,
    pub peak_scoped_bytes: usize,
}

/// Explicit finite structural work and cooperative wall-time allowance.
/// Memory describes scoped working data, never whole-process resident memory.
#[derive(Debug)]
pub struct StructuralBudget {
    usage: StructuralUsage,
    application_limit: u64,
    visit_limit: u64,
    memory_limit: usize,
    live_bytes: usize,
    started: Instant,
    deadline: Instant,
}
impl StructuralBudget {
    /// Reject limits above 2D visits, 8M applications, 120s or 256MiB.
    /// Zero limits are valid closed capacities; zero duration expires immediately.
    pub fn new(
        visits: u64,
        applications: u64,
        duration: Duration,
        bytes: usize,
    ) -> Result<Self, StructuralError> {
        if visits > 3_248_700
            || applications > 8_000_000
            || duration > Duration::from_secs(120)
            || bytes > 256 * 1024 * 1024
        {
            return Err(StructuralError::InvalidLimits);
        }
        let started = Instant::now();
        let deadline = started
            .checked_add(duration)
            .ok_or(StructuralError::InvalidLimits)?;
        Ok(Self {
            usage: StructuralUsage::default(),
            application_limit: applications,
            visit_limit: visits,
            memory_limit: bytes,
            live_bytes: 0,
            started,
            deadline,
        })
    }
    pub fn usage(&self) -> StructuralUsage {
        self.usage
    }
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
    fn check(&self) -> Result<(), StructuralError> {
        if Instant::now() >= self.deadline {
            Err(StructuralError::Deadline)
        } else {
            Ok(())
        }
    }
    fn visit_available(&self) -> Result<(), StructuralError> {
        self.check()?;
        if self.usage.compatible_visits == self.visit_limit {
            Err(StructuralError::TraversalCapacity)
        } else {
            Ok(())
        }
    }
    fn visit(&mut self) -> Result<(), StructuralError> {
        self.visit_available()?;
        self.usage.compatible_visits += 1;
        Ok(())
    }
    fn memory_available(&self, bytes: usize) -> Result<(), StructuralError> {
        self.check()?;
        if self
            .live_bytes
            .checked_add(bytes)
            .is_none_or(|live| live > self.memory_limit)
        {
            Err(StructuralError::MemoryCapacity)
        } else {
            Ok(())
        }
    }
    fn scoped<T>(
        &mut self,
        bytes: usize,
        operation: impl FnOnce(&mut Self) -> Result<T, StructuralError>,
    ) -> Result<T, StructuralError> {
        self.check()?;
        let live = self
            .live_bytes
            .checked_add(bytes)
            .ok_or(StructuralError::MemoryCapacity)?;
        if live > self.memory_limit {
            return Err(StructuralError::MemoryCapacity);
        }
        self.live_bytes = live;
        self.usage.peak_scoped_bytes = self.usage.peak_scoped_bytes.max(live);
        let result = operation(self);
        self.live_bytes -= bytes;
        result
    }
    fn application(&mut self) -> Result<(), StructuralError> {
        self.check()?;
        if self.usage.transformations == self.application_limit {
            return Err(StructuralError::TransformationCapacity);
        }
        self.usage.transformations += 1;
        Ok(())
    }
}

/// A global suit bijection in accepted c,d,h,s index order.
/// Construction is restricted to the complete immutable group, not external maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuitPermutation([u8; 4]);
const fn suit_group() -> [SuitPermutation; 24] {
    let mut result = [SuitPermutation([0, 1, 2, 3]); 24];
    let mut n = 0;
    let mut a = 0;
    while a < 4 {
        let mut b = 0;
        while b < 4 {
            let mut c = 0;
            while c < 4 {
                let mut d = 0;
                while d < 4 {
                    if a != b && a != c && a != d && b != c && b != d && c != d {
                        result[n] = SuitPermutation([a, b, c, d]);
                        n += 1;
                    }
                    d += 1;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
    result
}
const SUIT_GROUP: [SuitPermutation; 24] = suit_group();

#[derive(Debug, Clone, Copy, Default)]
pub struct StructuralMemory {
    pub representative_payload_bytes: usize,
    pub coverage_bytes: usize,
    pub inventory_bytes: usize,
    pub orbit_working_bytes: usize,
    pub bookkeeping_bytes: usize,
    pub peak_scoped_bytes: usize,
}
#[derive(Debug, Clone, Copy)]
pub struct CatalogStatistics {
    pub compatible_deals: u64,
    pub covered_deals: u64,
    pub address_checks: u64,
    pub transformations: u64,
    pub suit_only_classes: u64,
    pub self_reversing_classes: u64,
    pub combined_histogram: [u64; 49],
    pub suit_only_histogram: [u64; 49],
    pub self_reversing_histogram: [u64; 49],
    pub elapsed: Duration,
    pub memory: StructuralMemory,
}
#[derive(Debug)]
pub struct CanonicalCatalog {
    representatives: Vec<CanonicalMatchup>,
    statistics: CatalogStatistics,
}
impl CanonicalCatalog {
    /// One orbit-fill traversal, no retry or implicit reconstruction.
    /// Returned storage is reported separately from construction scratch.
    pub fn build(budget: &mut StructuralBudget) -> Result<Self, StructuralError> {
        const H: usize = 1326;
        const REPRESENTATIVES: usize = 47008;
        let started = Instant::now();
        let before = budget.usage();
        let bookkeeping = std::mem::size_of::<Self>()
            + std::mem::size_of::<StructuralBudget>()
            + 3 * std::mem::size_of::<Vec<u8>>()
            + std::mem::size_of_val(&SUIT_GROUP)
            + 2048;
        let estimated = memory_breakdown(REPRESENTATIVES, H * H, H, bookkeeping)?;
        budget.memory_available(estimated.peak_scoped_bytes)?;
        budget.visit_available()?;
        // Allocation is fallible. Requested sizes are checked before reservation;
        // allocator-reported capacities are rechecked before enumeration.
        let mut representatives = reserve::<CanonicalMatchup>(REPRESENTATIVES)?;
        let mut coverage = reserve::<u8>(H * H)?;
        coverage.resize(H * H, 0);
        let mut inventory = reserve::<(Combo, u64)>(H)?;
        for combo in crate::combos::all_combos() {
            if inventory.len() == H {
                return Err(StructuralError::Invariant("combo inventory excess"));
            }
            inventory.push((combo, combo.mask()));
        }
        if inventory.len() != H {
            return Err(StructuralError::Invariant("combo inventory incomplete"));
        }
        let memory = memory_breakdown(
            representatives.capacity(),
            coverage.capacity(),
            inventory.capacity(),
            bookkeeping,
        )?;
        budget.scoped(memory.peak_scoped_bytes, |budget| {
            let mut combined = [0u64; 49];
            let mut suit = [0u64; 49];
            let mut self_reversing = [0u64; 49];
            let mut covered = 0u64;
            for (i, &(first, first_mask)) in inventory.iter().enumerate() {
                for (j, &(second, second_mask)) in inventory.iter().enumerate() {
                    budget.usage.address_checks += 1;
                    if j % 256 == 0 {
                        budget.check()?;
                    }
                    if first_mask & second_mask != 0 {
                        continue;
                    }
                    budget.visit()?;
                    let key = i * H + j;
                    if coverage[key] != 0 {
                        continue;
                    }
                    let original = PrivateDeal::new(first, second)
                        .map_err(|_| StructuralError::Invariant("catalog overlap"))?;
                    // Scratch was already included in the enclosing memory scope.
                    let orbit = MatchupOrbit::build(original, budget)?;
                    let mapping = orbit.mapping();
                    if mapping.canonical().key() as usize != key
                        || mapping.canonical().deal() != original
                        || representatives
                            .last()
                            .is_some_and(|prior| prior.key() >= mapping.canonical().key())
                    {
                        return Err(StructuralError::Invariant("canonical discovery"));
                    }
                    if representatives.len() == REPRESENTATIVES {
                        return Err(StructuralError::Invariant("representative excess"));
                    }
                    for &member in orbit.members() {
                        mark_covered(&mut coverage, member, &mut covered)?;
                        budget.usage.covered_deals += 1;
                    }
                    let size = orbit.members().len();
                    combined[size] += 1;
                    suit[orbit.suit_only_size()] += if mapping.is_self_reversing() { 1 } else { 2 };
                    if mapping.is_self_reversing() {
                        self_reversing[size] += 1;
                    }
                    representatives.push(mapping.canonical());
                }
            }
            let compatible = budget.usage.compatible_visits - before.compatible_visits;
            if compatible != 1_624_350
                || covered != 1_624_350
                || representatives.len() != REPRESENTATIVES
            {
                return Err(StructuralError::Invariant("incomplete catalog"));
            }
            validate_histograms(&combined, &suit, &self_reversing)?;
            budget.check()?;
            let statistics = CatalogStatistics {
                compatible_deals: compatible,
                covered_deals: covered,
                address_checks: budget.usage.address_checks - before.address_checks,
                transformations: budget.usage.transformations - before.transformations,
                suit_only_classes: suit.iter().sum(),
                self_reversing_classes: self_reversing.iter().sum(),
                combined_histogram: combined,
                suit_only_histogram: suit,
                self_reversing_histogram: self_reversing,
                elapsed: started.elapsed(),
                memory,
            };
            Ok(Self {
                representatives,
                statistics,
            })
        })
    }
    pub fn representatives(&self) -> &[CanonicalMatchup] {
        &self.representatives
    }
    pub fn statistics(&self) -> CatalogStatistics {
        self.statistics
    }
}

fn mark_covered(
    slots: &mut [u8],
    deal: PrivateDeal,
    covered: &mut u64,
) -> Result<(), StructuralError> {
    let slot = slots
        .get_mut(deal_key(deal))
        .ok_or(StructuralError::Invariant("orbit address"))?;
    if *slot != 0 {
        return Err(StructuralError::Invariant("orbit overlap"));
    }
    *covered = covered
        .checked_add(1)
        .ok_or(StructuralError::Invariant("coverage overflow"))?;
    *slot = 1;
    Ok(())
}
fn reserve<T>(capacity: usize) -> Result<Vec<T>, StructuralError> {
    let mut vector = Vec::new();
    vector
        .try_reserve_exact(capacity)
        .map_err(|_| StructuralError::Allocation)?;
    Ok(vector)
}
fn memory_breakdown(
    representatives: usize,
    coverage: usize,
    inventory: usize,
    bookkeeping: usize,
) -> Result<StructuralMemory, StructuralError> {
    let representative_payload_bytes = representatives
        .checked_mul(std::mem::size_of::<CanonicalMatchup>())
        .ok_or(StructuralError::MemoryCapacity)?;
    let inventory_bytes = inventory
        .checked_mul(std::mem::size_of::<(Combo, u64)>())
        .ok_or(StructuralError::MemoryCapacity)?;
    let peak_scoped_bytes = [
        representative_payload_bytes,
        coverage,
        inventory_bytes,
        ORBIT_WORKING_BYTES,
        bookkeeping,
    ]
    .into_iter()
    .try_fold(0usize, |sum, bytes| sum.checked_add(bytes))
    .ok_or(StructuralError::MemoryCapacity)?;
    Ok(StructuralMemory {
        representative_payload_bytes,
        coverage_bytes: coverage,
        inventory_bytes,
        orbit_working_bytes: ORBIT_WORKING_BYTES,
        bookkeeping_bytes: bookkeeping,
        peak_scoped_bytes,
    })
}
fn validate_histograms(
    combined: &[u64; 49],
    suit: &[u64; 49],
    self_reversing: &[u64; 49],
) -> Result<(), StructuralError> {
    // Accepted independent Burnside/stabilizer expectations validate actual work.
    let mut expected_combined = [0; 49];
    for (size, count) in [(6, 13), (8, 2145), (12, 312), (24, 22269), (48, 22269)] {
        expected_combined[size] = count;
    }
    let mut expected_suit = [0; 49];
    for (size, count) in [(4, 4290), (6, 325), (12, 44538), (24, 44616)] {
        expected_suit[size] = count;
    }
    let mut expected_self = [0; 49];
    for (size, count) in [(6, 13), (12, 156), (24, 78)] {
        expected_self[size] = count;
    }
    if *combined != expected_combined || *suit != expected_suit || *self_reversing != expected_self
    {
        return Err(StructuralError::Invariant("catalog histograms"));
    }
    for histogram in [combined, suit] {
        let total: u64 = histogram
            .iter()
            .enumerate()
            .map(|(size, &count)| size as u64 * count)
            .sum();
        if total != 1_624_350 {
            return Err(StructuralError::Invariant("weighted coverage"));
        }
    }
    Ok(())
}
impl SuitPermutation {
    pub fn all() -> &'static [Self; 24] {
        &SUIT_GROUP
    }
    pub fn suit_indices(self) -> [u8; 4] {
        self.0
    }
    pub fn inverse(self) -> Self {
        let mut inverse = [0; 4];
        for (suit, image) in self.0.into_iter().enumerate() {
            inverse[usize::from(image)] = suit as u8;
        }
        Self(inverse)
    }
    fn card(self, card: Card) -> Result<Card, StructuralError> {
        Card::try_from_id(4 * (card.id() / 4) + self.0[usize::from(card.id() % 4)])
            .map_err(|_| StructuralError::Invariant("mapped card"))
    }
    fn combo(self, combo: Combo) -> Result<Combo, StructuralError> {
        let [a, b] = combo.cards();
        Combo::new(self.card(a)?, self.card(b)?)
            .map_err(|_| StructuralError::Invariant("mapped combo"))
    }
    fn deal(self, deal: PrivateDeal) -> Result<PrivateDeal, StructuralError> {
        PrivateDeal::new(
            self.combo(deal.hand(Position::SmallBlindButton))?,
            self.combo(deal.hand(Position::BigBlind))?,
        )
        .map_err(|_| StructuralError::Invariant("mapped overlap"))
    }
    /// Charge one standalone card application; preserve the accepted rank encoding.
    pub fn transform_card(
        self,
        card: Card,
        budget: &mut StructuralBudget,
    ) -> Result<Card, StructuralError> {
        budget.application()?;
        let result = self.card(card)?;
        budget.check()?;
        Ok(result)
    }
    /// Charge one whole-Combo application, without double-counting its cards.
    pub fn transform_combo(
        self,
        combo: Combo,
        budget: &mut StructuralBudget,
    ) -> Result<Combo, StructuralError> {
        budget.application()?;
        let result = self.combo(combo)?;
        budget.check()?;
        Ok(result)
    }
    /// Apply the same global permutation to all four private cards, charged once.
    pub fn transform_deal(
        self,
        deal: PrivateDeal,
        budget: &mut StructuralBudget,
    ) -> Result<PrivateDeal, StructuralError> {
        budget.application()?;
        let result = self.deal(deal)?;
        budget.check()?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combo_indices_match_independent_accepted_enumeration_and_boundaries() {
        for (expected, hand) in crate::combos::all_combos().enumerate() {
            assert_eq!(combo_index(hand), expected);
        }
        assert_eq!(crate::combos::all_combos().map(combo_index).min(), Some(0));
        assert_eq!(
            crate::combos::all_combos().map(combo_index).max(),
            Some(1325)
        );
    }
    #[test]
    fn inconsistent_coverage_associations_fail_without_recounting() {
        let mut hands = crate::combos::all_combos();
        let first = hands.next().unwrap();
        let second = hands.find(|&h| h.compatible(first)).unwrap();
        let deal = PrivateDeal::new(first, second).unwrap();
        let mut covered = 0;
        let mut slots = [0; 1326];
        mark_covered(&mut slots, deal, &mut covered).unwrap();
        assert_eq!(covered, 1);
        assert_eq!(
            mark_covered(&mut slots, deal, &mut covered),
            Err(StructuralError::Invariant("orbit overlap"))
        );
        assert_eq!(covered, 1);
        assert_eq!(
            mark_covered(&mut [], deal, &mut covered),
            Err(StructuralError::Invariant("orbit address"))
        );
    }
}
