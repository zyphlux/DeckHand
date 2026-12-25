namespace DeckHand;
// Explicit simulation used by contract checks and offline layout rendering only.
public sealed class SimulatedAdapter : IDeviceAdapter
{
    public int Writes { get; private set; }
    double volume=30,brightness=50,sdr=20;
    public Task<DeviceState> Read()=>Task.FromResult(new DeviceState(
        new([new("demo-audio","模拟音箱（测试）",true),new("demo-headset","模拟耳机（测试）",false),new("demo-hdmi","模拟 HDMI 音频（测试）",false)],(float)volume/100,false,null),
        [new("demo-display","模拟 HDR 显示器（测试）",0,0,1080,960,true,0,(uint)brightness,100,null) { Color=new("HDR",true,80+sdr*4,null) { DevicePath="demo-display" } }],[],null,"模拟状态"));
    public Task<double?> Execute(Command c)
    {
        Writes++;
        double? result=c.Type switch
        {
            "audio.volume.set"=>volume=c.Value!.Value,
            "display.brightness.set"=>brightness=c.Value!.Value,
            "display.sdrWhiteLevel.set"=>sdr=c.Value!.Value,
            _=>null
        };
        return Task.FromResult(result);
    }
    public void Dispose() { }
}
