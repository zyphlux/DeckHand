using System.Runtime.InteropServices;
using System.Text.Json;

namespace DeckHand;
/// <summary>
/// Keeps the Windows default communications device in step with the default device, so voice apps set to
/// "Default" (Discord, Teams, …) follow every switch — whether it came from DeckHand, the tray, or another tool.
/// Same behaviour as BarsikV/CommunicationDeviceSwitcherService (MIT): only multimedia-role changes trigger,
/// and only the communications role is written, so our own write never re-triggers the listener.
/// </summary>
public sealed class CommunicationSync : IDisposable
{
    public const string ExternalServiceName = "CommunicationDeviceSwitcherService";
    sealed record Settings(int Version = 1, bool Output = true, bool Input = false);

    readonly string path;
    readonly Action<string> log;
    readonly object gate = new();
    readonly Timer debounce;
    readonly IDisposable? subscription;
    Settings settings;
    int pending; // bit 0 = render, bit 1 = capture
    string? error;
    bool disposed;

    public CommunicationSync(string directory, Action<string> log)
    {
        path = Path.Combine(directory, "audio-sync.json");
        this.log = log;
        settings = Load();
        debounce = new Timer(_ => Flush(), null, Timeout.Infinite, Timeout.Infinite);
        try { subscription = AudioDevices.Watch(new Listener(this)); }
        catch (Exception ex) { error = "无法监听音频设备变化：" + ex.Message; log("comms-sync " + error); }
        // Something may have changed while DeckHand was not running.
        Queue(0); Queue(1);
    }

    public CommsSyncState Snapshot(AudioSnapshot output, AudioSnapshot? input)
    {
        Settings s; string? e;
        lock (gate) { s = settings; e = error; }
        string? Name(AudioSnapshot? audio, int flow) => AudioDevices.DefaultId(flow, 2) is string id ? audio?.Devices.FirstOrDefault(d => d.Id == id)?.Name ?? "未知设备" : null;
        return new(s.Output, s.Input, Name(output, 0), Name(input, 1), ExternalServiceInstalled(), e);
    }

    /// <summary>Turns sync on or off for "output" or "input". Enabling aligns immediately.</summary>
    public void Set(string which, bool enabled)
    {
        int flow = which switch { "output" => 0, "input" => 1, _ => throw new ArgumentException("未知的同步方向", nameof(which)) };
        lock (gate)
        {
            var next = flow == 0 ? settings with { Output = enabled } : settings with { Input = enabled };
            Save(next); settings = next;
        }
        if (enabled) Align(flow);
    }

    void Queue(int flow)
    {
        lock (gate)
        {
            if (disposed) return;
            pending |= 1 << flow;
            // Coalesce bursts (Windows sends one notification per role) and keep the COM callback non-blocking.
            debounce.Change(150, Timeout.Infinite);
        }
    }

    void Flush()
    {
        int flows;
        lock (gate) { flows = pending; pending = 0; }
        if ((flows & 1) != 0) Align(0);
        if ((flows & 2) != 0) Align(1);
    }

    void Align(int flow)
    {
        lock (gate) { if (disposed || !(flow == 0 ? settings.Output : settings.Input)) return; }
        var target = AudioDevices.DefaultId(flow, 1);
        if (target == null || target == AudioDevices.DefaultId(flow, 2)) return;
        try
        {
            AudioDevices.SetCommunications(target);
            lock (gate) error = null;
            log($"comms-sync {(flow == 0 ? "output" : "input")} -> {target}");
        }
        catch (Exception ex)
        {
            lock (gate) error = "通信设备同步失败：" + ex.Message;
            log("comms-sync failed: " + ex.Message);
        }
    }

    static bool ExternalServiceInstalled()
    {
        try { using var key = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Services\" + ExternalServiceName); return key != null; }
        catch (Exception) { return false; }
    }

    Settings Load()
    {
        try
        {
            if (!File.Exists(path)) return new();
            var value = JsonSerializer.Deserialize<Settings>(File.ReadAllText(path));
            return value is { Version: 1 } ? value : new();
        }
        catch (Exception ex) { log("comms-sync settings unreadable, using defaults: " + ex.Message); return new(); }
    }

    void Save(Settings value)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path)!);
        var temporary = path + "." + Guid.NewGuid().ToString("N") + ".tmp";
        try { File.WriteAllText(temporary, JsonSerializer.Serialize(value)); File.Move(temporary, path, true); }
        finally { if (File.Exists(temporary)) File.Delete(temporary); }
    }

    public void Dispose()
    {
        lock (gate) { if (disposed) return; disposed = true; }
        subscription?.Dispose();
        debounce.Dispose();
    }

    [ComVisible(true)]
    sealed class Listener(CommunicationSync owner) : AudioDevices.INotificationClient
    {
        public int OnDefaultDeviceChanged(int flow, int role, string? id)
        {
            // role 1 = eMultimedia; flow 0 = render, 1 = capture.
            if (role == 1 && flow is 0 or 1) owner.Queue(flow);
            return 0;
        }
        public int OnDeviceStateChanged(string id, uint state) => 0;
        public int OnDeviceAdded(string id) => 0;
        public int OnDeviceRemoved(string id) => 0;
        public int OnPropertyValueChanged(string id, AudioDevices.PropertyKey key) => 0;
    }
}
