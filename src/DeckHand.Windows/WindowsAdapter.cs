namespace DeckHand;
public sealed class WindowsAdapter : IDeviceAdapter, IPerformanceSource
{
    readonly IDisplayAdapter? displayAdapter;
    readonly CommunicationSync? comms;
    readonly BluetoothAudio bluetooth = new();
    readonly PerformanceSampler performance = new();
    public MetricsSnapshot Sample()=>performance.Sample();
    string bluetoothStatus = "未建立音频连接";
    public WindowsAdapter(IDisplayAdapter? displayAdapter=null, CommunicationSync? comms=null)
    { this.displayAdapter=displayAdapter; this.comms=comms; bluetooth.StatusChanged += value => bluetoothStatus = value; }
    public async Task<DeviceState> Read()
    {
        var audio = AudioDevices.Read();
        List<DisplayItem> displays;
        try { displays = displayAdapter == null ? Displays.Read() : await displayAdapter.Read(); }
        catch (Exception ex) { displays = [new("unavailable", "显示器读取失败",0,0,0,0,false,0,0,0,ex.Message)]; }
        List<BluetoothItem> phones = []; string? error = null;
        try { phones = await BluetoothAudio.Read(); } catch (Exception ex) { error = ex.Message; }
        var input = AudioDevices.Read(1);
        return new(audio, displays, phones, error, bluetoothStatus) { Input=input,ConnectedBluetoothId=bluetooth.ConnectedDeviceId,CommsSync=comms?.Snapshot(audio,input) };
    }
    public async Task<double?> Execute(Command c)
    {
        switch (c.Type)
        {
            case "audio.volume.set": AudioDevices.SetVolume((float)c.Value!.Value / 100); return AudioDevices.Read().Volume * 100;
            case "audio.output.set": AudioDevices.SetDefault(c.ResourceId!); return null;
            case "audio.input.set": AudioDevices.SetDefault(c.ResourceId!,1); return null;
            case "audio.input.volume.set": AudioDevices.SetVolume((float)c.Value!.Value/100,1); return AudioDevices.Read(1).Volume*100;
            case "audio.mute.set": AudioDevices.SetMute(c.Value==1,0); return c.Value;
            case "audio.input.mute.set": AudioDevices.SetMute(c.Value==1,1); return c.Value;
            case "display.brightness.set": return displayAdapter == null ? Displays.SetHardwarePercent(c.ResourceId!, c.Value!.Value) : await displayAdapter.Set(c);
            case "display.sdrWhiteLevel.set": return displayAdapter == null ? Displays.SetSdrBrightness(c.ResourceId!, c.Value!.Value) : await displayAdapter.Set(c);
            case "bluetooth.connect": await bluetooth.Connect(c.ResourceId!); return null;
            case "audio.commsync.set": (comms ?? throw new NotSupportedException("此实例未启用通信设备同步")).Set(c.ResourceId!, c.Value==1); return c.Value;
            case "bluetooth.disconnect": bluetooth.Dispose(); bluetoothStatus = "已断开"; return null;
            default: throw new NotSupportedException(c.Type);
        }
    }
    public void Dispose() { bluetooth.Dispose(); comms?.Dispose(); }
}
