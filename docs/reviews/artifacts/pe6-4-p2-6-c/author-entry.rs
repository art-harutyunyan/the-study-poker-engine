// Appended to a verbatim copy of the accepted native module. Not a production target.
fn author_main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ensure(args.len() == 2, "author/readback requires artifact directory")?;
    let base = PathBuf::from(&args[1]);
    ensure(base.is_absolute(), "absolute evidence directory")?;
    if args[0] == "readback" {
        let root = base.join("calibration");
        let p = Plan::decode(&read_bounded(&root.join("plan.bin"), MIB)?)?;
        let a = Authority::decode(&read_bounded(&root.join("authority-1.bin"), MIB)?)?;
        let replayed = replay(&root, &p)?;
        println!("REPLAY {} tail_bytes={} plan={} authority={}", summary(&replayed.state), replayed.tail.len(), hex(&p.id()), hex(&a.id()));
        for &i in &p.scope {
            println!("COMMIT ordinal={i} row={:?} counts={:?}", p.rows[i], replayed.state.committed[i]);
        }
        let bytes = read_bounded(&root.join("journal-1.bin"), MIB)?;
        for frame in bytes.chunks_exact(512) {
            println!("EVENT {:?}", Event::decode(frame.try_into().unwrap())?);
        }
        return Ok(());
    }
    ensure(args[0] == "author", "closed helper mode")?;
    ensure(!base.join("proposal.bin").exists() && !base.join("calibration").exists(), "fresh preparation")?;
    let started = Instant::now();
    let mut structural = StructuralBudget::new(1_624_350, 4_512_768, Duration::from_secs(120), 64 << 20).map_err(err)?;
    let mut source = SourceBudget::new(SourceLimits::ordinary()).map_err(err)?;
    let catalog = CanonicalCatalog::build(&mut structural).map_err(err)?;
    let inventory = SourceInventory::prepare(&catalog, &mut structural, &mut source).map_err(err)?;
    let selected = [
        ("S1", [0,1,2,3], 101, 6, true),
        ("S2", [0,4,8,12], 4361, 8, false),
        ("S3", [0,1,4,5], 198, 12, false),
        ("S4", [0,1,2,6], 104, 24, false),
        ("S5", [0,1,2,4], 102, 48, false),
        ("S6", [0,4,1,5], 4032, 12, true),
    ];
    let rows: Vec<Row> = inventory.mappings().iter().map(Row::from_mapping).collect();
    ensure(rows.len() == COUNT, "complete sealed inventory")?;
    let mut scope = Vec::with_capacity(6);
    for (label, tuple, key, orbit, self_reversing) in selected {
        let ordinal = rows.binary_search_by_key(&tuple, |r| r.tuple).map_err(|_| "representative absent")?;
        let row = &rows[ordinal];
        ensure(row.key == key && row.orbit == orbit && row.self_reversing == self_reversing, "selected row association")?;
        println!("SELECT {label} ordinal={ordinal} row={row:?} orientation={:?}", inventory.mappings()[ordinal].orientation());
        scope.push(ordinal);
    }
    scope.sort_unstable();
    let p = Plan {
        kind: 2,
        generator: ImplementationClaim::new("study-native-generator", "1.0.0", "eccbf6f931c90ae0e01aa11f383034c9c660ce4a").map_err(err)?,
        evaluator: ImplementationClaim::new("study-direct-seven", "1.0.0", "1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3").map_err(err)?,
        rows, scope,
        root: base.join("calibration"), initial_workers: 2, max_workers: 2,
        limits: Limits {attempts: 6, boards: 10_273_824, task_wall: 115_000_000_000, wall: 840_000_000_000, data: 64*MIB, stack: 4*MIB, disk: 16*MIB},
        extensions: false, approval: "owner-PE6.4-P2.6-C-2026-12-12".into(), identity: Default::default(), inventory_identity: Default::default(),
    };
    p.validate()?;
    let a = Authority {plan: p.id(), session: 1, previous: [0;32], scope: p.scope.clone(), workers: 2, attempts: 6, boards: 10_273_824, wall: p.limits.wall, task_wall: p.limits.task_wall, data: p.limits.data, stack: p.limits.stack, disk: p.limits.disk, retries: vec![], approval: p.approval.clone()};
    a.validate(&p, &Projection::new(&p))?;
    let bytes = p.encode();
    ensure(Plan::decode(&bytes)?.encode() == bytes, "plan codec round trip")?;
    let auth = a.encode();
    ensure(Authority::decode(&auth)?.encode() == auth, "authority codec round trip")?;
    ensure(started.elapsed() < Duration::from_secs(120), "author overall deadline")?;
    persist_new(&base.join("proposal.bin"), &bytes)?;
    persist_new(&base.join("authority.bin"), &auth)?;
    println!("PLAN id={} inventory={} authority={} required_data={} root={} scope={:?} limits={:?}", hex(&p.id()), hex(&p.inventory_id()), hex(&a.id()), p.required_data()?, p.root.display(), p.scope, p.limits);
    println!("AUTHOR elapsed_ns={} structural={:?} source={:?} catalog={:?} evaluator_calls=0", ns(started.elapsed()), structural.usage(), source.usage(), catalog.statistics());
    Ok(())
}
fn main() -> std::process::ExitCode {
    match author_main() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); std::process::ExitCode::FAILURE }
    }
}
