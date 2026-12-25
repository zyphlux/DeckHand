using System.Diagnostics;
namespace DeskControl;
// A fresh, bounded worker per request isolates non-cancellable driver calls.
public sealed class DisplayWorker : IDisplayAdapter
{
    public async Task<List<DisplayItem>> Read() => (await Call(new(Guid.NewGuid().ToString(),"display.read"))).Displays!;
    public async Task<double> Set(Command command) => (await Call(command)).Value!.Value;
    static async Task<DisplayReply> Call(Command command)
    {
        using var process = Process.Start(new ProcessStartInfo(Environment.ProcessPath!,"--display-worker")
        { UseShellExecute=false,CreateNoWindow=true,WindowStyle=ProcessWindowStyle.Hidden,RedirectStandardInput=true,RedirectStandardOutput=true }) ?? throw new IOException("显示器工作进程启动失败");
        using var timeout=new CancellationTokenSource(TimeSpan.FromSeconds(10));
        try
        {
            await PipeProtocol.Write(process.StandardInput.BaseStream,command,timeout.Token);
            var reply=await PipeProtocol.Read<DisplayReply>(process.StandardOutput.BaseStream,timeout.Token);
            await process.WaitForExitAsync(timeout.Token);
            if(reply.Error!=null)throw new InvalidOperationException(reply.Error);
            return reply;
        }
        catch(OperationCanceledException) { throw new TimeoutException("显示器调用超时，工作进程已终止；写入可能已发生，请刷新确认"); }
        finally { if(!process.HasExited) { process.Kill(true); await process.WaitForExitAsync(); } }
    }
    public static async Task Run()
    {
        DisplayReply reply;
        try
        {
            var command=await PipeProtocol.Read<Command>(Console.OpenStandardInput(),CancellationToken.None);
            if(command.Version!=1)throw new InvalidDataException("工作进程协议版本不兼容");
            reply=command.Type switch
            {
                "display.read"=>new(Displays.Read()),
                "display.brightness.set"=>new(Value:Displays.SetHardwarePercent(command.ResourceId!,command.Value!.Value)),
                "display.sdrWhiteLevel.set"=>new(Value:Displays.SetSdrBrightness(command.ResourceId!,command.Value!.Value)),
                _=>throw new NotSupportedException("不支持的显示器操作")
            };
        }
        catch(Exception ex){reply=new(Error:ex.Message);}
        await PipeProtocol.Write(Console.OpenStandardOutput(),reply,CancellationToken.None);
    }
}
