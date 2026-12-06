param(
    [ValidateSet('Inspect','Library','Execute')][string]$Mode='Inspect',
    [switch]$FutureOwnerApproval,
    [string]$ReviewedSourceIdentity,
    [string]$ReviewedWrapperSha256,
    [string]$ApprovedExecutablePath,
    [string]$ApprovedExecutableSha256,
    [string]$InputIdentity,
    [string]$ExecutionReview,
    [Security.SecureString]$Authorization
)
$ErrorActionPreference='Stop'

# Library loading does not launch a process, create an attempt, or grant authorization.
if ($null -eq ('Pe3Safety.Core' -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace Pe3Safety {
    public sealed class Result {
        public bool Success { get; internal set; }
        public bool Started { get; internal set; }
        public int? ExitCode { get; internal set; }
        public bool TimedOut { get; internal set; }
        public bool Overflow { get; internal set; }
        public bool CleanupConfirmed { get; internal set; }
        public bool RootExited { get; internal set; }
        public uint ActiveAfter { get; internal set; }
        public bool ReadersStopped { get; internal set; }
        public bool OutputClosed { get; internal set; }
        public bool WatchdogStopped { get; internal set; }
        public long RawBytes { get; internal set; }
        public long RetainedBytes { get; internal set; }
        public string Error { get; internal set; }
        public uint ProcessId { get; internal set; }
        public long ElapsedMs { get; internal set; }
    }

    internal static class Native {
        internal static readonly IntPtr Invalid = new IntPtr(-1);
        [StructLayout(LayoutKind.Sequential)] internal struct UnicodeString { internal ushort Length, MaximumLength; internal IntPtr Buffer; }
        [StructLayout(LayoutKind.Sequential)] internal struct ObjectAttributes { internal int Length; internal IntPtr RootDirectory, ObjectName; internal uint Attributes; internal IntPtr SecurityDescriptor, SecurityQualityOfService; }
        [StructLayout(LayoutKind.Sequential)] internal struct IoStatus { internal IntPtr Status, Information; }
        [StructLayout(LayoutKind.Sequential)] internal struct FileInfo { internal uint Attributes; internal System.Runtime.InteropServices.ComTypes.FILETIME Creation, Access, Write; internal uint Volume, SizeHigh, SizeLow, Links, IndexHigh, IndexLow; }
        [StructLayout(LayoutKind.Sequential)] internal struct Security { internal int Length; internal IntPtr Descriptor; [MarshalAs(UnmanagedType.Bool)] internal bool Inherit; }
        [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] internal struct Startup {
            internal int Size; internal string Reserved, Desktop, Title; internal uint X,Y,XSize,YSize,XChars,YChars,Fill,Flags; internal ushort Show,ReservedSize; internal IntPtr ReservedBytes,In,Out,Err;
        }
        [StructLayout(LayoutKind.Sequential)] internal struct StartupEx { internal Startup Basic; internal IntPtr Attributes; }
        [StructLayout(LayoutKind.Sequential)] internal struct ProcessInfo { internal IntPtr Process, Thread; internal uint ProcessId, ThreadId; }
        [StructLayout(LayoutKind.Sequential)] internal struct BasicLimits { internal long ProcessTime, JobTime; internal uint Flags; internal UIntPtr MinimumWorkingSet, MaximumWorkingSet; internal uint ActiveLimit; internal UIntPtr Affinity; internal uint Priority, Scheduling; }
        [StructLayout(LayoutKind.Sequential)] internal struct IoCounters { internal ulong ReadOperations,WriteOperations,OtherOperations,ReadBytes,WriteBytes,OtherBytes; }
        [StructLayout(LayoutKind.Sequential)] internal struct Limits { internal BasicLimits Basic; internal IoCounters Io; internal UIntPtr ProcessMemory,JobMemory,PeakProcessMemory,PeakJobMemory; }
        [StructLayout(LayoutKind.Sequential)] internal struct Accounting { internal long User,Kernel,PeriodUser,PeriodKernel; internal uint Faults,Total,Active,Terminated; }
        [StructLayout(LayoutKind.Sequential)] internal struct Overlapped { internal UIntPtr Internal, InternalHigh; internal uint Offset, OffsetHigh; internal IntPtr Event; }
        [DllImport("ntdll.dll")] internal static extern int NtCreateFile(out IntPtr handle,uint access,ref ObjectAttributes attributes,out IoStatus status,IntPtr allocation,uint fileAttributes,uint share,uint disposition,uint options,IntPtr ea,uint eaLength);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool GetFileInformationByHandle(IntPtr handle,out FileInfo information);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool CloseHandle(IntPtr handle);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool DuplicateHandle(IntPtr sourceProcess,IntPtr source,IntPtr targetProcess,out IntPtr target,uint access,[MarshalAs(UnmanagedType.Bool)] bool inherit,uint options);
        [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode)] internal static extern IntPtr CreateJobObject(IntPtr attributes,string name);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool SetInformationJobObject(IntPtr job,int kind,ref Limits limits,uint length);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool QueryInformationJobObject(IntPtr job,int kind,out Accounting accounting,uint length,IntPtr returned);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool TerminateJobObject(IntPtr job,uint exit);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool IsProcessInJob(IntPtr process,IntPtr job,[MarshalAs(UnmanagedType.Bool)] out bool inside);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool InitializeProcThreadAttributeList(IntPtr list,int count,uint flags,ref IntPtr size);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool UpdateProcThreadAttribute(IntPtr list,uint flags,IntPtr attribute,IntPtr value,IntPtr size,IntPtr previous,IntPtr returned);
        [DllImport("kernel32.dll")] internal static extern void DeleteProcThreadAttributeList(IntPtr list);
        [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool CreateProcess(string application,StringBuilder command,IntPtr processAttributes,IntPtr threadAttributes,[MarshalAs(UnmanagedType.Bool)] bool inherit,uint flags,IntPtr environment,string cwd,ref StartupEx startup,out ProcessInfo process);
        [DllImport("kernel32.dll",SetLastError=true)] internal static extern uint ResumeThread(IntPtr thread);
        [DllImport("kernel32.dll",SetLastError=true)] internal static extern uint WaitForSingleObject(IntPtr handle,uint milliseconds);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool GetExitCodeProcess(IntPtr process,out uint exit);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool TerminateProcess(IntPtr process,uint exit);
        [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode)] internal static extern IntPtr CreateNamedPipe(string name,uint open,uint mode,uint instances,uint outBuffer,uint inBuffer,uint timeout,IntPtr security);
        [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode)] internal static extern IntPtr CreateFile(string name,uint access,uint share,ref Security security,uint disposition,uint flags,IntPtr template);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool ConnectNamedPipe(IntPtr pipe,IntPtr overlapped);
        [DllImport("kernel32.dll",SetLastError=true)] internal static extern IntPtr CreateEvent(IntPtr security,[MarshalAs(UnmanagedType.Bool)] bool manual,[MarshalAs(UnmanagedType.Bool)] bool initial,string name);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool ResetEvent(IntPtr handle);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool ReadFile(IntPtr handle,IntPtr buffer,uint count,out uint read,IntPtr overlapped);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool GetOverlappedResult(IntPtr handle,IntPtr overlapped,out uint read,[MarshalAs(UnmanagedType.Bool)] bool wait);
        [DllImport("kernel32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool CancelIoEx(IntPtr handle,IntPtr overlapped);
        internal static Exception Failure(string operation) { int code=Marshal.GetLastWin32Error(); return new Win32Exception(code,operation+" (Win32="+code+")"); }
        internal static void Require(bool ok,string operation) { if (!ok) throw Failure(operation); }
        internal static bool Valid(IntPtr h) { return h!=IntPtr.Zero && h!=Invalid; }
    }

    internal sealed class DirectoryLease : IDisposable {
        internal readonly List<IntPtr> Handles=new List<IntPtr>();
        public void Dispose() {
            Exception error=null;
            for (int i=Handles.Count-1;i>=0;i--) if (!Native.CloseHandle(Handles[i]) && error==null) error=Native.Failure("Close directory handle");
            Handles.Clear();
            if (error!=null) throw error;
        }
    }

    // One overlapped read at a time; neither a reader thread nor a synchronous pipe read exists.
    internal sealed class Capture {
        internal IntPtr Read,Write,Event,Operation,Buffer;
        internal bool Pending,Eof;
        internal const int Capacity=16384;
        internal void Open() {
            Event=Native.CreateEvent(IntPtr.Zero,true,false,null);
            if (!Native.Valid(Event)) throw Native.Failure("Create capture event");
            Operation=Marshal.AllocHGlobal(Marshal.SizeOf(typeof(Native.Overlapped)));
            Buffer=Marshal.AllocHGlobal(Capacity);
            Reset();
            string name=@"\\.\pipe\pe3-synthetic-capture-"+Guid.NewGuid().ToString("N");
            Read=Native.CreateNamedPipe(name,0x40080001,8,1,Capacity,Capacity,0,IntPtr.Zero);
            if (!Native.Valid(Read)) throw Native.Failure("Create overlapped capture pipe");
            Native.Security security=new Native.Security(); security.Length=Marshal.SizeOf(typeof(Native.Security)); security.Inherit=true;
            Write=Native.CreateFile(name,0x40000000,0,ref security,3,0,IntPtr.Zero);
            if (!Native.Valid(Write)) throw Native.Failure("Open capture writer");
            // The writer is already connected. ERROR_PIPE_CONNECTED is documented success here.
            if (!Native.ConnectNamedPipe(Read,Operation)) {
                int error=Marshal.GetLastWin32Error();
                if (error==997) { Pending=true; throw new IOException("Unexpected pending capture connection"); }
                if (error!=535) throw new Win32Exception(error,"Connect capture pipe");
            }
        }
        private void Reset() {
            Native.Require(Native.ResetEvent(Event),"Reset capture event");
            Native.Overlapped op=new Native.Overlapped(); op.Event=Event;
            Marshal.StructureToPtr(op,Operation,false);
        }
        internal byte[] Poll() {
            if (Eof) return null;
            uint count; bool ok;
            if (Pending) {
                ok=Native.GetOverlappedResult(Read,Operation,out count,false);
                if (!ok) {
                    int error=Marshal.GetLastWin32Error();
                    if (error==996) return null;
                    Pending=false;
                    if (error==109) { Eof=true; return null; }
                    throw new Win32Exception(error,"Complete capture read");
                }
                Pending=false;
            } else {
                Reset();
                ok=Native.ReadFile(Read,Buffer,Capacity,out count,Operation);
                if (!ok) {
                    int error=Marshal.GetLastWin32Error();
                    if (error==997) { Pending=true; return null; }
                    if (error==109) { Eof=true; return null; }
                    throw new Win32Exception(error,"Begin capture read");
                }
            }
            if (count==0) { Eof=true; return null; }
            byte[] bytes=new byte[count]; Marshal.Copy(Buffer,bytes,0,(int)count); return bytes;
        }
        internal void CloseWriter() { Close(ref Write,"Close capture writer"); }
        private static void Close(ref IntPtr handle,string label) {
            if (!Native.Valid(handle)) { handle=IntPtr.Zero; return; }
            IntPtr previous=handle; handle=IntPtr.Zero;
            Native.Require(Native.CloseHandle(previous),label);
        }
        internal bool Stop(int milliseconds,Result result) {
            bool confirmed=true;
            try { CloseWriter(); } catch(Exception e) { Core.Record(result,e.Message); confirmed=false; }
            if (Pending) {
                if (!Native.CancelIoEx(Read,Operation)) {
                    int error=Marshal.GetLastWin32Error();
                    if (error!=1168) { Core.Record(result,new Win32Exception(error,"Cancel capture read").Message); confirmed=false; }
                }
                Stopwatch clock=Stopwatch.StartNew();
                while (true) {
                    uint count;
                    if (Native.GetOverlappedResult(Read,Operation,out count,false)) { Pending=false; break; }
                    int error=Marshal.GetLastWin32Error();
                    if (error!=996) {
                        Pending=false;
                        if (error!=995 && error!=109) { Core.Record(result,new Win32Exception(error,"Acknowledge capture cancellation").Message); confirmed=false; }
                        break;
                    }
                    if (clock.ElapsedMilliseconds>=milliseconds) { Core.Record(result,"Capture cancellation acknowledgement expired"); confirmed=false; break; }
                    Thread.Sleep(1);
                }
            }
            try { Close(ref Read,"Close capture reader"); } catch(Exception e) { Core.Record(result,e.Message); confirmed=false; }
            if (!Pending) {
                try { Close(ref Event,"Close capture event"); } catch(Exception e) { Core.Record(result,e.Message); confirmed=false; }
                if (Operation!=IntPtr.Zero) { Marshal.FreeHGlobal(Operation); Operation=IntPtr.Zero; }
                if (Buffer!=IntPtr.Zero) { Marshal.FreeHGlobal(Buffer); Buffer=IntPtr.Zero; }
            }
            // On unacknowledged I/O retain its event/buffers: freeing kernel-owned memory is unsafe.
            return confirmed && !Pending;
        }
    }

    public static class Core {
        private static int pendingWatchdogs;
        public static int PendingWatchdogs { get { return Interlocked.CompareExchange(ref pendingWatchdogs,0,0); } }
        internal static void Record(Result result,string error) { result.Error=String.IsNullOrEmpty(result.Error)?error:result.Error+"; "+error; }
        private static IntPtr OpenRelative(IntPtr parent,string name,bool create,bool writableParent) {
            IntPtr text=Marshal.StringToHGlobalUni(name), unicode=IntPtr.Zero;
            try {
                Native.UnicodeString value=new Native.UnicodeString(); value.Length=checked((ushort)(name.Length*2)); value.MaximumLength=checked((ushort)(value.Length+2)); value.Buffer=text;
                unicode=Marshal.AllocHGlobal(Marshal.SizeOf(typeof(Native.UnicodeString))); Marshal.StructureToPtr(value,unicode,false);
                Native.ObjectAttributes attributes=new Native.ObjectAttributes(); attributes.Length=Marshal.SizeOf(typeof(Native.ObjectAttributes)); attributes.RootDirectory=parent; attributes.ObjectName=unicode; attributes.Attributes=0x40;
                Native.IoStatus status; IntPtr handle;
                // FILE_CREATE rejects every pre-existing object. Existing components are opened as
                // the reparse object itself, then checked before becoming a RootDirectory handle.
                // Directory data/list access makes deny-delete sharing effective; attribute-only
                // handles do not provide the required rename-substitution protection.
                int code=Native.NtCreateFile(out handle,writableParent?0x100085u:0x100081u,ref attributes,out status,IntPtr.Zero,0x10,3,create?2u:1u,create?0x21u:0x200020u,IntPtr.Zero,0);
                if (code<0) throw new IOException("Exclusive directory operation rejected at "+name+"; NTSTATUS=0x"+unchecked((uint)code).ToString("X8"));
                if (!Native.Valid(handle)) throw new IOException("Directory operation returned invalid handle");
                try {
                    Native.FileInfo info; Native.Require(Native.GetFileInformationByHandle(handle,out info),"Inspect directory handle");
                    if ((info.Attributes&0x10)==0 || (info.Attributes&0x400)!=0) throw new IOException("Directory or ancestor is a reparse point or unexpected object");
                } catch { Native.CloseHandle(handle); throw; }
                return handle;
            } finally { if (unicode!=IntPtr.Zero) Marshal.FreeHGlobal(unicode); Marshal.FreeHGlobal(text); }
        }
        public static IDisposable CreateDirectoryExclusive(string path) {
            if (String.IsNullOrEmpty(path) || path.Length<4 || !Char.IsLetter(path[0]) || path[1]!=':' || path[2]!='\\' || path.IndexOf('/')>=0) throw new ArgumentException("A normal absolute local drive path is required");
            string full=Path.GetFullPath(path);
            if (!String.Equals(full,path,StringComparison.OrdinalIgnoreCase)) throw new ArgumentException("Directory path must be canonical");
            string[] segments=path.Substring(3).Split('\\');
            foreach(string segment in segments) if (segment.Length==0 || segment=="." || segment==".." || segment.EndsWith(".") || segment.EndsWith(" ") || segment.IndexOfAny(new char[]{':','*','?','"','<','>','|'})>=0) throw new ArgumentException("Invalid directory component");
            DirectoryLease lease=new DirectoryLease();
            try {
                IntPtr parent=OpenRelative(IntPtr.Zero,@"\??\"+path.Substring(0,3),false,segments.Length==1); lease.Handles.Add(parent);
                for (int i=0;i<segments.Length;i++) { parent=OpenRelative(parent,segments[i],i==segments.Length-1,i==segments.Length-2); lease.Handles.Add(parent); }
                return lease;
            } catch { lease.Dispose(); throw; }
        }
        private static uint Active(IntPtr job) {
            Native.Accounting info; Native.Require(Native.QueryInformationJobObject(job,1,out info,(uint)Marshal.SizeOf(typeof(Native.Accounting)),IntPtr.Zero),"Query Job active process count"); return info.Active;
        }
        private static bool Exited(IntPtr process) {
            uint wait=Native.WaitForSingleObject(process,0);
            if (wait==0) return true;
            if (wait==258) return false;
            throw Native.Failure("Poll root process exit");
        }
        private static void Close(ref IntPtr handle,Result result,string label) {
            if (!Native.Valid(handle)) { handle=IntPtr.Zero; return; }
            IntPtr old=handle; handle=IntPtr.Zero;
            if (!Native.CloseHandle(old)) Record(result,Native.Failure(label).Message);
        }
        public static Result Run(string executable,string arguments,string cwd,string output,int timeoutMs,int cleanupMs,long outputCap,string fault) {
            if (timeoutMs<=0 || cleanupMs<=0 || outputCap<=0) throw new ArgumentOutOfRangeException("Positive bounds required");
            if (String.IsNullOrEmpty(executable) || !Path.IsPathRooted(executable) || executable.IndexOf('"')>=0 || String.IsNullOrEmpty(cwd) || String.IsNullOrEmpty(output)) throw new ArgumentException("Absolute executable, cwd and output required");
            if (!String.IsNullOrEmpty(fault) && fault!="after-launch" && fault!="capture-failure" && fault!="reader-block" && fault!="orphan-report" && fault!="cleanup-report" && fault!="watchdog-start" && fault!="flush-failure" && fault!="watchdog-delayed") throw new ArgumentException("Unknown synthetic fault");
            Result result=new Result(); result.Error=""; result.ActiveAfter=0;
            Stopwatch elapsed=Stopwatch.StartNew();
            IntPtr job=IntPtr.Zero,watchdogJob=IntPtr.Zero,input=IntPtr.Zero,list=IntPtr.Zero,handles=IntPtr.Zero,jobs=IntPtr.Zero;
            bool listInitialized=false; Native.ProcessInfo process=new Native.ProcessInfo();
            Capture capture=new Capture(); FileStream file=null; Thread watchdog=null; bool watchdogStarted=false; ManualResetEvent cancel=new ManualResetEvent(false);
            int guardExpired=0; string guardError=null;
            try {
                file=new FileStream(output,FileMode.CreateNew,FileAccess.Write,FileShare.Read);
                capture.Open();
                job=Native.CreateJobObject(IntPtr.Zero,null); if (!Native.Valid(job)) throw Native.Failure("Create Job");
                Native.Limits limits=new Native.Limits(); limits.Basic.Flags=0x2000;
                Native.Require(Native.SetInformationJobObject(job,9,ref limits,(uint)Marshal.SizeOf(typeof(Native.Limits))),"Set kill-on-close Job limit");
                Native.Security security=new Native.Security(); security.Length=Marshal.SizeOf(typeof(Native.Security)); security.Inherit=true;
                input=Native.CreateFile("NUL",0x80000000,3,ref security,3,0,IntPtr.Zero); if (!Native.Valid(input)) throw Native.Failure("Open null stdin");
                IntPtr size=IntPtr.Zero;
                bool sizing=Native.InitializeProcThreadAttributeList(IntPtr.Zero,2,0,ref size);
                int sizingError=Marshal.GetLastWin32Error();
                if (sizing || sizingError!=122 || size==IntPtr.Zero) throw new Win32Exception(sizingError,"Size process attributes");
                list=Marshal.AllocHGlobal(size); Native.Require(Native.InitializeProcThreadAttributeList(list,2,0,ref size),"Initialize process attributes"); listInitialized=true;
                handles=Marshal.AllocHGlobal(IntPtr.Size*2); Marshal.WriteIntPtr(handles,0,capture.Write); Marshal.WriteIntPtr(handles,IntPtr.Size,input);
                Native.Require(Native.UpdateProcThreadAttribute(list,0,new IntPtr(0x20002),handles,new IntPtr(IntPtr.Size*2),IntPtr.Zero,IntPtr.Zero),"Restrict inherited handles");
                jobs=Marshal.AllocHGlobal(IntPtr.Size); Marshal.WriteIntPtr(jobs,job);
                // Creation-time assignment eliminates the suspended-but-not-contained crash window.
                // Unsupported Windows versions fail closed before any process is created.
                Native.Require(Native.UpdateProcThreadAttribute(list,0,new IntPtr(0x2000D),jobs,new IntPtr(IntPtr.Size),IntPtr.Zero,IntPtr.Zero),"Assign creation-time Job list");
                Native.StartupEx startup=new Native.StartupEx(); startup.Basic.Size=Marshal.SizeOf(typeof(Native.StartupEx)); startup.Basic.Flags=0x100; startup.Basic.In=input; startup.Basic.Out=capture.Write; startup.Basic.Err=capture.Write; startup.Attributes=list;
                Native.Require(Native.CreateProcess(executable,new StringBuilder("\""+executable+"\" "+arguments),IntPtr.Zero,IntPtr.Zero,true,0x08080004,IntPtr.Zero,cwd,ref startup,out process),"Create suspended contained process");
                result.Started=true; result.ProcessId=process.ProcessId;
                bool inside; Native.Require(Native.IsProcessInJob(process.Process,job,out inside),"Verify root Job membership"); if (!inside) throw new IOException("Created root is not contained");
                Native.Require(Native.DuplicateHandle(new IntPtr(-1),job,new IntPtr(-1),out watchdogJob,0,false,2),"Duplicate independently owned watchdog Job handle");
                IntPtr guardedJob=watchdogJob;
                watchdog=new Thread(delegate() {
                    try {
                        if (fault=="watchdog-delayed") Thread.Sleep(timeoutMs+cleanupMs+200);
                        int remaining=(int)Math.Max(0,(long)timeoutMs-elapsed.ElapsedMilliseconds);
                        if (!cancel.WaitOne(remaining)) {
                            Interlocked.Exchange(ref guardExpired,1);
                            if (!Native.TerminateJobObject(guardedJob,1460)) guardError=Native.Failure("Watchdog terminate Job").Message;
                        }
                    } catch(Exception e) { guardError=e.Message; }
                    finally {
                        if (!Native.CloseHandle(guardedJob)) guardError=Native.Failure("Close watchdog-owned Job handle").Message;
                        Interlocked.Decrement(ref pendingWatchdogs);
                    }
                }); watchdog.IsBackground=true; watchdog.Name="Pe3Safety watchdog";
                if (fault=="watchdog-start") throw new IOException("Synthetic watchdog start failure");
                Interlocked.Increment(ref pendingWatchdogs);
                try { watchdog.Start(); watchdogStarted=true; }
                catch { Interlocked.Decrement(ref pendingWatchdogs); throw; }
                if (elapsed.ElapsedMilliseconds>=timeoutMs) { result.TimedOut=true; throw new TimeoutException("Outer guard expired before resume"); }
                if (Native.ResumeThread(process.Thread)==UInt32.MaxValue) throw Native.Failure("Resume contained root");
                capture.CloseWriter(); Close(ref input,result,"Close inherited stdin");
                if (fault=="after-launch") throw new IOException("Synthetic exception after launch");
                if (fault=="capture-failure") throw new IOException("Synthetic capture failure");
                bool block=fault=="reader-block";
                while (true) {
                    byte[] bytes=capture.Poll();
                    if (bytes!=null) {
                        result.RawBytes=checked(result.RawBytes+bytes.Length);
                        int retain=(int)Math.Min((long)bytes.Length,outputCap-result.RetainedBytes);
                        if (retain>0) { file.Write(bytes,0,retain); result.RetainedBytes+=retain; }
                        if (result.RawBytes>outputCap) { result.Overflow=true; throw new IOException("Output ceiling exceeded"); }
                    }
                    if (block && capture.Pending) throw new IOException("Synthetic blocked capture operation");
                    if (Interlocked.CompareExchange(ref guardExpired,0,0)!=0 || elapsed.ElapsedMilliseconds>=timeoutMs) { result.TimedOut=true; throw new TimeoutException("Outer process guard expired"); }
                    if (Exited(process.Process) && Active(job)==0 && capture.Eof) break;
                    if (bytes==null) Thread.Sleep(2);
                }
            } catch(Exception e) { Record(result,e.Message); }
            finally {
                Stopwatch cleanup=Stopwatch.StartNew(); bool termination=true,watchdogStopped=true;
                // Unconditional even after normal exit: normal root exit does not establish tree exit.
                if (Native.Valid(job) && !Native.TerminateJobObject(job,1)) { Record(result,Native.Failure("Finally terminate Job").Message); termination=false; }
                if (result.Started) {
                    try {
                        // Job termination is asynchronous. A second root kill can return access
                        // denied while that successful termination is pending; acknowledge exit
                        // instead. Root-only termination is merely a fallback after Job failure.
                        if (!termination && !Exited(process.Process) && !Native.TerminateProcess(process.Process,1)) { Record(result,Native.Failure("Finally terminate root").Message); }
                        do {
                            result.RootExited=Exited(process.Process); result.ActiveAfter=Active(job);
                            if (result.RootExited && result.ActiveAfter==0) break;
                            Thread.Sleep(1);
                        } while (cleanup.ElapsedMilliseconds<cleanupMs);
                        if (result.RootExited) { uint exit; Native.Require(Native.GetExitCodeProcess(process.Process,out exit),"Read root exit code"); result.ExitCode=unchecked((int)exit); }
                    } catch(Exception e) { Record(result,e.Message); termination=false; }
                } else result.RootExited=true;
                try {
                    cancel.Set();
                    if (watchdogStarted) { watchdogStopped=watchdog.Join(Math.Max(0,cleanupMs-(int)Math.Min(cleanup.ElapsedMilliseconds,cleanupMs))); if (!watchdogStopped) Record(result,"Watchdog shutdown acknowledgement expired"); }
                } catch(Exception e) { watchdogStopped=false; Record(result,e.Message); }
                result.WatchdogStopped=watchdogStopped;
                result.TimedOut=result.TimedOut || Interlocked.CompareExchange(ref guardExpired,0,0)!=0;
                if (guardError!=null) { Record(result,guardError); termination=false; }
                result.ReadersStopped=capture.Stop(Math.Max(0,cleanupMs-(int)Math.Min(cleanup.ElapsedMilliseconds,cleanupMs)),result);
                try { if (file!=null) { if (fault=="flush-failure") throw new IOException("Synthetic flush failure"); file.Flush(true); } }
                catch(Exception e) { Record(result,e.Message); }
                finally {
                    try { if (file!=null) file.Dispose(); result.OutputClosed=true; }
                    catch(Exception e) { Record(result,e.Message); result.OutputClosed=false; }
                }
                Close(ref process.Thread,result,"Close root thread"); Close(ref process.Process,result,"Close root process"); Close(ref input,result,"Close stdin");
                Close(ref job,result,"Close Job");
                // Only an unstarted watchdog leaves ownership with this thread.
                // A live watchdog retains its own handle until its finally completes.
                if (!watchdogStarted) Close(ref watchdogJob,result,"Close unstarted watchdog Job handle");
                if (listInitialized) Native.DeleteProcThreadAttributeList(list);
                if (list!=IntPtr.Zero) Marshal.FreeHGlobal(list);
                if (handles!=IntPtr.Zero) Marshal.FreeHGlobal(handles);
                if (jobs!=IntPtr.Zero) Marshal.FreeHGlobal(jobs);
                if (watchdogStopped) cancel.Dispose();
                result.CleanupConfirmed=termination && result.RootExited && result.ActiveAfter==0 && result.ReadersStopped && result.OutputClosed && watchdogStopped;
                if (!result.CleanupConfirmed) Record(result,"Process/capture cleanup unconfirmed");
            }
            if (fault=="orphan-report") { result.ActiveAfter=1; result.CleanupConfirmed=false; Record(result,"Synthetic unaccounted descendant report"); }
            if (fault=="cleanup-report") { result.CleanupConfirmed=false; Record(result,"Synthetic cleanup acknowledgement failure"); }
            result.ElapsedMs=elapsed.ElapsedMilliseconds;
            result.Success=result.Started && result.ExitCode==0 && result.CleanupConfirmed && !result.TimedOut && !result.Overflow && String.IsNullOrEmpty(result.Error);
            return result;
        }
    }
}
'@
}


# Durable evidence helpers are library functions; loading them creates no permit.
function New-Pe3Marker([string]$Path, [string]$Content) {
    $stream=[IO.FileStream]::new($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
    try {
        $bytes=[Text.Encoding]::UTF8.GetBytes($Content)
        $stream.Write($bytes,0,$bytes.Length)
        $stream.Flush($true)
    } finally { $stream.Dispose() }
}
function Get-Pe3ConsumptionState([string]$Marker, [string]$Ledger) {
    # Absence must be positively established; access errors are uncertainty.
    $markerExists=$true
    try { [void][IO.File]::GetAttributes($Marker) }
    catch [IO.FileNotFoundException] { $markerExists=$false }
    catch [IO.DirectoryNotFoundException] { $markerExists=$false }
    catch { return 'CONSUMPTION UNCERTAIN' }
    $records=@(); $uncertain=$false
    try {
        $text=[IO.File]::ReadAllText($Ledger)
        foreach ($line in ($text -split "`n")) {
            if ($line.Trim().Length -eq 0) { continue }
            try { $records+=($line | ConvertFrom-Json -ErrorAction Stop) }
            catch { $uncertain=$true }
        }
    } catch [IO.FileNotFoundException] { }
      catch [IO.DirectoryNotFoundException] { }
      catch { $uncertain=$true }
    foreach ($record in $records) {
        if ($null -ne $record.PSObject.Properties['phase'] -and $record.phase -eq 'INVOKED') { return 'CONSUMED' }
    }
    if ($markerExists -or $uncertain) { return 'CONSUMPTION UNCERTAIN' }
    foreach ($record in $records) {
        if ($null -eq $record.PSObject.Properties['phase'] -or $record.phase -notin @('PREPARED','REVIEWED')) { return 'CONSUMPTION UNCERTAIN' }
    }
    return 'NOT STARTED'
}
function Add-Pe3Ledger([string]$Path, $Value) {
    $phases=@('PREPARED','REVIEWED','ABOUT_TO_INVOKE','INVOKED','TERMINAL')
    if ($null -eq $Value.phase -or $Value.phase -notin $phases) { throw 'Invalid ledger phase' }
    # An exclusive writer prevents concurrent appends or races between inspection and write.
    $stream=[IO.FileStream]::new($Path,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::Read)
    try {
        if ($stream.Length -gt 60000) { throw 'Ledger exceeds bounded metadata allowance' }
        $old=New-Object byte[] ([int]$stream.Length)
        if ($old.Length -gt 0 -and $stream.Read($old,0,$old.Length) -ne $old.Length) { throw 'Short ledger read' }
        $last=-1
        foreach ($line in ([Text.Encoding]::UTF8.GetString($old) -split "`n")) {
            if ($line.Trim().Length -eq 0) { continue }
            $record=$line | ConvertFrom-Json -ErrorAction Stop
            $index=[Array]::IndexOf($phases,[string]$record.phase)
            if ($index -le $last) { throw 'Invalid or nonmonotonic durable ledger' }
            $last=$index
        }
        $next=[Array]::IndexOf($phases,[string]$Value.phase)
        if ($next -le $last) { throw 'Ledger state cannot repeat or move backwards' }
        $json=($Value | ConvertTo-Json -Depth 14 -Compress)+"`n"
        $bytes=[Text.Encoding]::UTF8.GetBytes($json)
        if ($stream.Length+$bytes.Length -gt 60000) { throw 'Ledger metadata limit exceeded' }
        [void]$stream.Seek(0,[IO.SeekOrigin]::End)
        $stream.Write($bytes,0,$bytes.Length); $stream.Flush($true)
    } finally { $stream.Dispose() }
}


function Get-Pe3Hash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256 -ErrorAction Stop).Hash.ToLowerInvariant() }
function Get-Pe3Git([string]$Repo, [string[]]$Arguments) {
    $value=& git -C $Repo -c ("safe.directory="+$Repo.Replace('\','/')) @Arguments
    if ($LASTEXITCODE -ne 0) { throw ('Git gate failed: '+($Arguments -join ' ')) }
    return (($value -join "`n").Trim())
}
function Test-Pe3Runtime([string]$Repo, [string]$Source, [string]$Binary, [string]$BinaryHash) {
    if (@(Get-ChildItem Env:PE3*).Count -ne 0) { throw 'Existing PE3 variables; no execution' }
    if (@(Get-Process | Where-Object { $_.ProcessName -match '^(cargo|rustc|equity_supervised|reference_supervised|reference_full_supervised)' }).Count -ne 0) { throw 'Competing build or calculation process' }
    if ((Get-Pe3Git $Repo @('rev-parse','HEAD')) -cne $Source -or
        (Get-Pe3Git $Repo @('branch','--show-current')) -cne 'feature/pe3-heads-up-equity' -or
        (Get-Pe3Git $Repo @('status','--porcelain=v1','--untracked-files=all')) -ne '' -or
        (Get-Pe3Git $Repo @('remote','get-url','origin')) -cne 'https://github.com/art-harutyunyan/the-study-poker-engine.git') { throw 'Wrong source, branch, origin or dirty checkout' }
    $compiler=(& rustc -Vv) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $compiler -notmatch '(?m)^release: 1\.100\.1$' -or $compiler -notmatch '(?m)^host: x86_64-pc-windows-msvc$') { throw 'Wrong native stable compiler' }
    if ((Get-Pe3Hash $Binary) -cne $BinaryHash) { throw 'Reviewed executable hash mismatch' }
    $compiled=[Text.Encoding]::UTF8.GetString([IO.File]::ReadAllBytes($Binary))
    if (-not $compiled.Contains($Repo)) { throw 'Compiled manifest directory does not match checkout' }
    $mutex=[Threading.Mutex]::new($false,'Local\TheStudyPe3EquitySupervisor')
    $owned=$false
    try { $owned=$mutex.WaitOne(0); if (-not $owned) { throw 'Supervisor mutex occupied' } }
    finally { if ($owned) { $mutex.ReleaseMutex() }; $mutex.Dispose() }
    return $compiler
}
function Get-Pe3HistoricalInventory([string]$Directory, [string]$Exclude) {
    foreach ($item in Get-ChildItem -LiteralPath $Directory -Force -ErrorAction Stop) {
        if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw 'Reparse object in historical evidence tree' }
        if ($item.FullName -eq $Exclude) { continue }
        if ($item.PSIsContainer) { Get-Pe3HistoricalInventory $item.FullName $Exclude }
        else { [ordered]@{path=$item.FullName;bytes=$item.Length;sha256=(Get-Pe3Hash $item.FullName)} }
    }
}
function Invoke-Pe3FutureExecution {
    # This function is NEVER called by self-tests. Explicit future owner approval is essential.
    $fixedInput='As_Kh|Qc_Qd:3.0,As_Ac:10.0,2c_3d:0.0|max=1'
    if (-not $FutureOwnerApproval -or $ReviewedSourceIdentity -cnotmatch '^[0-9a-f]{40}$' -or
        $ReviewedWrapperSha256 -cnotmatch '^[0-9a-f]{64}$' -or $ApprovedExecutableSha256 -cnotmatch '^[0-9a-f]{64}$' -or
        $InputIdentity -cne $fixedInput -or [string]::IsNullOrWhiteSpace($ExecutionReview) -or $null -eq $Authorization) {
        throw 'Genuine mode requires separate future owner approval, exact source/input, reviewed wrapper/executable hashes, review reference and supplied authorization'
    }
    $ptr=[IntPtr]::Zero; $plain=$null; $lease=$null; $ledger=$null; $marker=$null; $invocationInitiated=$false; $result=$null; $executionEnvironmentOwned=$false
    $terminal=[ordered]@{phase='TERMINAL';retries=0;classification='NOT STARTED';consumption='NOT STARTED';invocation_initiated=$false;process_started=$false}
    try {
        $ptr=[Runtime.InteropServices.Marshal]::SecureStringToBSTR($Authorization)
        $plain=[Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)
        $digest=[Security.Cryptography.SHA256]::Create()
        try { $actual=-join ($digest.ComputeHash([Text.Encoding]::UTF8.GetBytes($plain)) | ForEach-Object { $_.ToString('x2') }) } finally { $digest.Dispose() }
        # A digest is not a reusable execution authorization.
        if ($actual -cne '2b8d299a7abec9562cc00cc9a2f581fe8d573e4a3d8a0ec997e37c3bbf069646') { throw 'Wrong authorization identity' }
        $repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..')).TrimEnd('\')
        if ((Get-Pe3Git $repo @('rev-parse','--show-toplevel')).Replace('/','\') -ine $repo) { throw 'Wrong checkout directory' }
        if ((Get-Pe3Hash $PSCommandPath) -cne $ReviewedWrapperSha256) { throw 'Unreviewed wrapper bytes' }
        $binary=[IO.Path]::GetFullPath($ApprovedExecutablePath)
        $releaseRoot=Join-Path $repo 'target\release\'
        if (-not $binary.StartsWith($releaseRoot,[StringComparison]::OrdinalIgnoreCase) -or
            [IO.Path]::GetFileName($binary) -notmatch '^equity_supervised-[0-9a-f]+\.exe$') { throw 'Expected native release equity test executable' }
        $compiler=Test-Pe3Runtime $repo $ReviewedSourceIdentity $binary $ApprovedExecutableSha256
        $cargo=(Get-Command cargo -CommandType Application -ErrorAction Stop).Source
        $store=Join-Path (Split-Path $repo -Parent) 'pe3-experiment-evidence'
        if (-not [IO.Directory]::Exists($store)) { throw 'Established sibling evidence root missing' }
        $free=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($store)).AvailableFreeSpace
        if ($free -lt 5MB) { throw 'Insufficient external evidence space' }
        $rng=[Security.Cryptography.RandomNumberGenerator]::Create(); $random=New-Object byte[] 16
        try { $rng.GetBytes($random) } finally { $rng.Dispose() }
        $attempt=-join ($random | ForEach-Object { $_.ToString('x2') })
        $directory=Join-Path $store ('PublicRange-'+$ReviewedSourceIdentity+'-'+$attempt)
        # Atomic native create returns a lease holding the entire ancestor chain.
        $lease=[Pe3Safety.Core]::CreateDirectoryExclusive($directory)
        $ledger=Join-Path $directory 'attempt-ledger.jsonl'
        $marker=Join-Path $store ('PublicRange-'+$ReviewedSourceIdentity+'.consumed')
        $attemptMarker=Join-Path $directory 'invocation.consumed'
        $output=Join-Path $directory 'supervised-output.txt'
        $inventory=@()
        foreach ($history in @($store,(Join-Path (Split-Path $repo -Parent) 'pe3-reference-attempt-evidence'),(Join-Path (Split-Path $repo -Parent) 'pe3-reference-full-attempt-evidence'))) {
            $inventory+=@(Get-Pe3HistoricalInventory $history $directory)
        }
        $inputPaths=@('Cargo.toml','Cargo.lock','rust-toolchain.toml','src/lib.rs','src/cards.rs','src/combos.rs','src/evaluator.rs','src/equity.rs','src/ranges.rs','tests/equity_supervised.rs','tests/support/pe3_supervisor.rs')
        $snapshots=@($inputPaths | ForEach-Object { [ordered]@{path=$_;sha256=(Get-Pe3Hash (Join-Path $repo $_))} })
        $arguments='test --release --locked --test equity_supervised pe3_public_range_supervisor -- --ignored --exact --nocapture --test-threads=1'
        $identity=[ordered]@{source=$ReviewedSourceIdentity;attempt=$attempt;input=$fixedInput;allowance=1;retries=0}
        New-Pe3Marker (Join-Path $directory 'execution-wrapper.ps1') ([IO.File]::ReadAllText($PSCommandPath))
        Add-Pe3Ledger $ledger ([ordered]@{phase='PREPARED';utc=[DateTime]::UtcNow.ToString('o');identity=$identity;cwd=$repo;compiler=$compiler;cargo=$cargo;binary=$binary;binary_sha256=$ApprovedExecutableSha256;wrapper_sha256=$ReviewedWrapperSha256;source_snapshots=$snapshots;historical_inventory=$inventory;owner_scope='one public range parent and one calculation child; no retries';command=('cargo '+$arguments);parent='pe3_public_range_supervisor';child='pe3_public_range_child';api='study_poker_engine::ranges::range_equity';conditioned='Qc Qd probability1';max_matchups=1;limits=@{cooperative_ms=115000;child_hard_ms=120000;memory_bytes=536870912;output_bytes=1048576;parent_reserve=65536;monitor_gap_ms=250;outer_ms=130000};comparison=@{label='historical prediction only, not actual output';hero=0.42835150767620706;villain=0.571648492323793};procedural_only='no internal production one-use permit'})
        Add-Pe3Ledger $ledger @{phase='REVIEWED';reference=$ExecutionReview;utc=[DateTime]::UtcNow.ToString('o')}
        $null=Test-Pe3Runtime $repo $ReviewedSourceIdentity $binary $ApprovedExecutableSha256
        if ((Get-Pe3Hash $PSCommandPath) -cne $ReviewedWrapperSha256) { throw 'Wrapper changed after review' }
        foreach ($snapshot in $snapshots) { if ((Get-Pe3Hash (Join-Path $repo $snapshot.path)) -cne $snapshot.sha256) { throw 'Build input changed' } }
        $metadata=(Get-Item -LiteralPath $ledger).Length + (Get-Item -LiteralPath (Join-Path $directory 'execution-wrapper.ps1')).Length
        if ($metadata+8192 -gt 65536) { throw 'Evidence metadata exceeds reserved budget' }
        # Existence becomes authoritative even if a subsequent write/flush/ledger operation fails.
        New-Pe3Marker $marker ($identity | ConvertTo-Json -Compress)
        New-Pe3Marker $attemptMarker ($identity | ConvertTo-Json -Compress)
        Add-Pe3Ledger $ledger @{phase='ABOUT_TO_INVOKE';identity=$identity;utc=[DateTime]::UtcNow.ToString('o');consumption='CONSUMPTION UNCERTAIN';retry=$false}
        $executionEnvironmentOwned=$true
        $env:PE3_AUTHORIZATION=$plain
        $env:PE3_RANGE_INPUT=$fixedInput
        $env:PE3_REVIEWED_SHA=$ReviewedSourceIdentity
        # Durably account the invocation initiation before entering the sole process-start API.
        $invocationInitiated=$true
        Add-Pe3Ledger $ledger @{phase='INVOKED';identity=$identity;utc=[DateTime]::UtcNow.ToString('o');consumption='CONSUMED'}
        $result=[Pe3Safety.Core]::Run($cargo,$arguments,$repo,$output,130000,5000,983040,'')
        $terminal.process_started=$result.Started
        $terminal.actual=$result
        $terminal.classification=if ($result.Success) { 'PROCESS COMPLETED; actual range verification requires independent evidence review' } else { 'FAILED OR ABORTED; NO RETRY' }
    } catch {
        $terminal.error=$_.Exception.Message
        if ($invocationInitiated) { $terminal.classification='FAILED OR AMBIGUOUS; NO RETRY' }
    } finally {
        if ($executionEnvironmentOwned) {
            Remove-Item Env:PE3_AUTHORIZATION -ErrorAction SilentlyContinue
            Remove-Item Env:PE3_RANGE_INPUT -ErrorAction SilentlyContinue
            Remove-Item Env:PE3_REVIEWED_SHA -ErrorAction SilentlyContinue
        }
        $plain=$null
        if ($ptr -ne [IntPtr]::Zero) { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr) }
        $terminal.invocation_initiated=$invocationInitiated
        if ($null -ne $marker -and $null -ne $ledger) {
            $terminal.consumption=Get-Pe3ConsumptionState $marker $ledger
            if ($invocationInitiated) { $terminal.consumption='CONSUMED' }
            if ($terminal.consumption -eq 'CONSUMPTION UNCERTAIN') { $terminal.classification='CONSUMPTION UNCERTAIN; NO RETRY' }
            $terminal.utc=[DateTime]::UtcNow.ToString('o')
            $terminal.execution_env_cleared=(@(Get-ChildItem Env:PE3*).Count -eq 0)
            try { Add-Pe3Ledger $ledger $terminal }
            catch { $terminal.terminal_write_error=$_.Exception.Message; $terminal.classification='EVIDENCE INCOMPLETE; NO RETRY' }
        }
        if ($null -ne $lease) { $lease.Dispose() }
    }
    $terminal | ConvertTo-Json -Depth 12
    if ($null -ne $result -and $result.Success -and -not $terminal.Contains('terminal_write_error')) { return }
    throw 'No successful verified execution disposition; no retry permitted'
}

if ($Mode -eq 'Inspect') {
    Write-Output 'INERT: no execution. Genuine mode requires separate future owner approval and exact reviewed runtime identities.'
} elseif ($Mode -eq 'Execute') {
    Invoke-Pe3FutureExecution
}

