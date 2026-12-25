namespace DeckHand;
public record AudioItem(string Id, string Name, bool IsDefault);
public record AudioSnapshot(List<AudioItem> Devices, float Volume, bool Muted, string? Error);
public record BluetoothItem(string Id, string Name);
public record ColorState(string Mode, bool? HdrSupported, double? SdrWhiteNits, string? Error)
{
    public string? DevicePath { get; init; }
    public string? FriendlyName { get; init; }
    public double? SdrPercent => SdrWhiteNits is double nits ? (nits - 80) / 4 : null;
}
public record DisplayItem(string Id, string Name, int Left, int Top, int Width, int Height, bool BrightnessSupported, uint Minimum, uint Current, uint Maximum, string? Error)
{
    public ColorState Color { get; init; } = new("Unknown", null, null, "未读取色彩状态");
}
public record DeviceState(AudioSnapshot Audio, List<DisplayItem> Displays, List<BluetoothItem> Bluetooth, string? BluetoothError, string BluetoothStatus)
{
    public AudioSnapshot? Input { get; init; }
    public string? ConnectedBluetoothId { get; init; }
    public List<SavedAction> Actions { get; init; } = [];
    public List<SavedScene> Scenes { get; init; } = [];
    public string? WorkflowError { get; init; }
    public CommsSyncState? CommsSync { get; init; }
}
/// <summary>Keeps the default communications device equal to the default device (what Discord and other voice apps use when set to "Default").</summary>
public record CommsSyncState(bool Output, bool Input, string? OutputDevice, string? InputDevice, bool ExternalService, string? Error);
public record StateEnvelope(string Epoch, long Sequence, DateTimeOffset ObservedAt, DeviceState Devices);
public record Command(string Id, string Type, string? ResourceId = null, double? Value = null, int Version = 1, SavedAction? Action = null, SavedScene? Scene = null);
public record Reply(string Id, bool Success, string Code, string Message, StateEnvelope? State = null, double? Value = null, MetricsSnapshot? Metrics = null);
public interface IDeviceAdapter : IDisposable
{
    Task<DeviceState> Read();
    Task<double?> Execute(Command command);
}
public record WindowSettings(int Version = 1, double Left = 100, double Top = 100, double Width = 720, double Height = 650, int Page = 0, bool TouchPaging = false, bool Kiosk = false, int Zone = 0);
public interface IDisplayAdapter
{
    Task<List<DisplayItem>> Read();
    Task<double> Set(Command command);
}
public record DisplayReply(List<DisplayItem>? Displays = null, double? Value = null, string? Error = null);
public record MetricsSnapshot(DateTimeOffset ObservedAt, double? CpuPercent, ulong MemoryUsed, ulong MemoryTotal, double? ReceiveBytesPerSecond, double? SendBytesPerSecond, string? Error);
public interface IPerformanceSource { MetricsSnapshot Sample(); }
public record SavedAction(string Id, string Name, string Target, string? Shortcut = null);
public record SceneStep(string Type, string? ResourceId = null, double? Value = null);
public record SavedScene(string Id, string Name, List<SceneStep> Steps);
public record WorkflowProfile(int Version, List<SavedAction> Actions, List<SavedScene> Scenes);
