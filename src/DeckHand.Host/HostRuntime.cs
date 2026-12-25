using System.Diagnostics;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
namespace DeckHand;
public static class HostRuntime
{
    static readonly Lazy<string> dataDirectory = new(() => MigrateLegacyData(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"DeckHand")));
    public static string DataDirectory => dataDirectory.Value;

    // The project was called Desk Control. Copy its settings once, keep the old folder as a backup.
    public static string MigrateLegacyData(string target)
    {
        var legacy = Path.Combine(Path.GetDirectoryName(target)!,"DeskControl");
        if (Directory.Exists(target) || !Directory.Exists(legacy)) return target;
        var staging = target + ".migrating-" + Guid.NewGuid().ToString("N");
        try
        {
            Directory.CreateDirectory(staging);
            foreach (var file in Directory.GetFiles(legacy,"*.json")) File.Copy(file,Path.Combine(staging,Path.GetFileName(file)));
            // Desktop and host may start together; whichever moves first wins and the other discards its copy.
            Directory.Move(staging,target);
        }
        catch (IOException) { } catch (UnauthorizedAccessException) { }
        finally { if (Directory.Exists(staging)) try { Directory.Delete(staging,true); } catch (IOException) { } }
        return target;
    }
    public static string PipeName => "DeckHand.M3." + Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(WindowsIdentity.GetCurrent().User!.Value)))[..16] + "." + Process.GetCurrentProcess().SessionId + Environment.GetEnvironmentVariable("DECKHAND_TEST_INSTANCE");
    public static async Task Run()
    {
        // Named mutex protects host startup. Session-scoped name separates interactive sessions.
        using var mutex = new Mutex(false,"Local\\"+PipeName);
        bool acquired;
        try { acquired = mutex.WaitOne(0); } catch (AbandonedMutexException) { acquired = true; }
        if (!acquired) return;
        // Keep OS mutex ownership on this initiating thread until process termination.
        using var adapter = new WorkflowAdapter(new WindowsAdapter(new DisplayWorker(),CreateCommsSync()),DataDirectory,Shortcuts.Execute);
        var service = new CommandService(adapter,Log);
        using var stop = new CancellationTokenSource();
        await PipeProtocol.Serve(PipeName,async command =>
        {
            if (command.Type == "host.ping" && command.Version == 1) return new(command.Id,true,"OK","主机在线");
            if (command.Type == "host.stop" && command.Version == 1)
            { _ = Task.Run(async () => { await Task.Delay(300); stop.Cancel(); }); return new(command.Id,true,"OK","主机正在退出"); }
            return await service.Handle(command);
        },stop.Token);
    }
    // Test instances share the real data folder and devices, so they never run the background sync.
    static CommunicationSync? CreateCommsSync() => Environment.GetEnvironmentVariable("DECKHAND_TEST_INSTANCE") is { Length: > 0 } ? null : new CommunicationSync(DataDirectory,Log);
    static readonly object LogGate = new();
    public static void Log(string value)
    {
        try
        {
            lock (LogGate)
            {
                Directory.CreateDirectory(DataDirectory);
                var file = Path.Combine(DataDirectory,"host.log");
                if (File.Exists(file) && new FileInfo(file).Length > 1024*1024) File.Move(file,file+".1",true);
                File.AppendAllText(file,$"{DateTimeOffset.UtcNow:O} {value}\n");
            }
        }
        catch (IOException) { } catch (UnauthorizedAccessException) { }
    }
}
public sealed class HostClient
{
    readonly Func<Command,Task<Reply>>? transport;
    public HostClient(Func<Command,Task<Reply>>? transport=null) => this.transport=transport;
    public StateEnvelope? State { get; private set; }
    public event Action<StateEnvelope>? StateChanged;
    public async Task EnsureStarted()
    {
        if(transport!=null)return;
        try { await PipeProtocol.Call(HostRuntime.PipeName,new(Guid.NewGuid().ToString(),"host.ping"),200); return; }
        catch (Exception ex) when (ex is IOException or TimeoutException or OperationCanceledException) { }
        Process.Start(new ProcessStartInfo(Environment.ProcessPath!,"--host") { UseShellExecute=false, CreateNoWindow=true, WindowStyle=ProcessWindowStyle.Hidden });
        for (int i=0;i<20;i++)
        {
            try { await PipeProtocol.Call(HostRuntime.PipeName,new(Guid.NewGuid().ToString(),"host.ping"),300); return; }
            catch (Exception ex) when (ex is IOException or TimeoutException or OperationCanceledException) { await Task.Delay(150); }
        }
        throw new IOException("后台主机启动失败");
    }
    public async Task<Reply> Send(string type,string? resource=null,double? value=null,SavedAction? action=null,SavedScene? scene=null)
    {
        // Never replay timed-out commands. Reconnect explicitly before another request.
        var command = new Command(Guid.NewGuid().ToString(),type,resource,value,Action:action,Scene:scene);
        var reply = transport==null ? await PipeProtocol.Call(HostRuntime.PipeName,command) : await transport(command);
        if (!reply.Success) throw new InvalidOperationException(reply.Code+" · "+reply.Message);
        if (reply.State is StateEnvelope next && (State == null || next.Epoch != State.Epoch || next.Sequence > State.Sequence))
        {
            State = next;
            StateChanged?.Invoke(next);
        }
        return reply;
    }
    public async Task<DeviceState> Refresh() { await Send("state.get"); return State!.Devices; }
    public async Task<double> Set(string type,string resource,double value) => (await Send(type,resource,value)).Value ?? value;
}
