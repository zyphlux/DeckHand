namespace DeckHand;
public sealed class CommandService(IDeviceAdapter adapter, Action<string>? log = null)
{
    readonly SemaphoreSlim gate = new(1);
    readonly Dictionary<string, (Command Command, Reply Reply)> completed = new();
    readonly Queue<string> order = new();
    readonly string epoch = Guid.NewGuid().ToString("N");
    long sequence;
    public async Task<Reply> Handle(Command c)
    {
        if (c.Version != 1) return new(c.Id,false,"VERSION_MISMATCH","协议版本不兼容");
        if (!Guid.TryParse(c.Id,out _)) return new(c.Id,false,"INVALID_ARGUMENT","命令 ID 无效");
        var numeric = c.Type is "audio.volume.set" or "audio.input.volume.set" or "display.brightness.set" or "display.sdrWhiteLevel.set";
        if (numeric && (c.Value is not double value || !double.IsFinite(value) || value < 0 || value > 100)) return new(c.Id,false,"INVALID_ARGUMENT","数值必须为 0–100");
        if (c.Type is "audio.mute.set" or "audio.input.mute.set")
            if(c.Value is not (0 or 1))return new(c.Id,false,"INVALID_ARGUMENT","静音值必须为 0 或 1");
        if (c.Type is "audio.output.set" or "audio.input.set" or "display.brightness.set" or "display.sdrWhiteLevel.set" or "bluetooth.connect" or "action.run" or "action.delete" or "scene.run" or "scene.delete")
            if (string.IsNullOrWhiteSpace(c.ResourceId) || c.ResourceId.Length > 2048) return new(c.Id,false,"INVALID_ARGUMENT","设备标识无效");
        if (c.Type == "audio.commsync.set" && (c.ResourceId is not ("output" or "input") || c.Value is not (0 or 1))) return new(c.Id,false,"INVALID_ARGUMENT","同步方向必须为 output/input，值为 0 或 1");
        if (c.Type is not ("state.get" or "audio.commsync.set" or "metrics.get" or "audio.volume.set" or "audio.output.set" or "audio.input.set" or "audio.input.volume.set" or "audio.mute.set" or "audio.input.mute.set" or "display.brightness.set" or "display.sdrWhiteLevel.set" or "bluetooth.connect" or "bluetooth.disconnect" or "action.save" or "action.run" or "action.delete" or "scene.save" or "scene.run" or "scene.delete")) return new(c.Id,false,"NOT_SUPPORTED","不支持的动作");
        if (!await gate.WaitAsync(TimeSpan.FromSeconds(2))) return new(c.Id,false,"BUSY","主机忙，请稍后重试");
        try
        {
            if (completed.TryGetValue(c.Id,out var previous)) return System.Text.Json.JsonSerializer.Serialize(previous.Command) == System.Text.Json.JsonSerializer.Serialize(c) ? previous.Reply : new(c.Id,false,"ID_CONFLICT","相同 ID 不得提交不同命令");
            Reply reply;
            try
            {
                if(c.Type=="metrics.get" && adapter is IPerformanceSource metrics)
                    reply=new(c.Id,true,"OK","监控采样",Metrics:metrics.Sample());
                else
                {
                var executedValue = c.Type == "state.get" ? null : await adapter.Execute(c);
                // A failed observation after a write must not imply the write did not happen.
                var observed = await adapter.Read();
                var state = new StateEnvelope(epoch,++sequence,DateTimeOffset.UtcNow,observed);
                reply = new(c.Id,true,"OK","已完成",state,executedValue);
                }
            }
            catch (Exception ex) { reply = new(c.Id,false,"UNKNOWN",$"结果未确认：{ex.Message}"); }
            completed[c.Id] = (c, reply); order.Enqueue(c.Id);
            if (order.Count > 256) completed.Remove(order.Dequeue());
            log?.Invoke($"{c.Id} {c.Type} {reply.Code}");
            return reply;
        }
        finally { gate.Release(); }
    }
}
