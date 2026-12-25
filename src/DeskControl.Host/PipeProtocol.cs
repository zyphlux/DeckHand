using System.IO.Pipes;
using System.Text.Json;
using System.Buffers.Binary;
namespace DeskControl;
public static class PipeProtocol
{
    public const int MaximumBytes = 1024 * 1024;
    public static async Task Write<T>(Stream stream,T value,CancellationToken ct)
    {
        var data = JsonSerializer.SerializeToUtf8Bytes(value);
        if (data.Length > MaximumBytes) throw new InvalidDataException("消息过大");
        var size = new byte[4]; BinaryPrimitives.WriteInt32LittleEndian(size,data.Length);
        await stream.WriteAsync(size,ct); await stream.WriteAsync(data,ct); await stream.FlushAsync(ct);
    }
    public static async Task<T> Read<T>(Stream stream,CancellationToken ct)
    {
        var size = new byte[4]; await stream.ReadExactlyAsync(size,ct);
        int length = BinaryPrimitives.ReadInt32LittleEndian(size);
        if (length < 1 || length > MaximumBytes) throw new InvalidDataException("消息长度无效");
        var data = new byte[length]; await stream.ReadExactlyAsync(data,ct);
        return JsonSerializer.Deserialize<T>(data) ?? throw new InvalidDataException("空消息");
    }
    public static async Task Serve(string name,Func<Command,Task<Reply>> handler,CancellationToken ct)
    {
        var active = new List<Task>();
        try
        {
            while (!ct.IsCancellationRequested)
            {
                var pipe = new NamedPipeServerStream(name,PipeDirection.InOut,8,PipeTransmissionMode.Byte,PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly);
                try { await pipe.WaitForConnectionAsync(ct); }
                catch { pipe.Dispose(); throw; }
                active.RemoveAll(t => t.IsCompleted);
                active.Add(ServeOne(pipe,handler,ct));
                if (active.Count >= 7) await Task.WhenAny(active);
            }
        }
        catch (OperationCanceledException) when (ct.IsCancellationRequested) { }
        finally { await Task.WhenAll(active); }
    }
    static async Task ServeOne(NamedPipeServerStream pipe,Func<Command,Task<Reply>> handler,CancellationToken stop)
    {
        using (pipe)
        using (var timeout = CancellationTokenSource.CreateLinkedTokenSource(stop))
        {
            timeout.CancelAfter(TimeSpan.FromSeconds(30));
            try
            {
                var command = await Read<Command>(pipe,timeout.Token);
                var reply = await handler(command);
                await Write(pipe,reply,timeout.Token);
            }
            catch (Exception ex) when (ex is IOException or OperationCanceledException or JsonException or InvalidDataException) { }
        }
    }
    public static async Task<Reply> Call(string name,Command command,int connectTimeout = 2000)
    {
        using var pipe = new NamedPipeClientStream(".",name,PipeDirection.InOut,PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly);
        using var ct = new CancellationTokenSource(TimeSpan.FromSeconds(35));
        await pipe.ConnectAsync(connectTimeout,ct.Token);
        await Write(pipe,command,ct.Token);
        return await Read<Reply>(pipe,ct.Token);
    }
}
