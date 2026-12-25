using System.Runtime.InteropServices;
using System.Net.NetworkInformation;
using System.Diagnostics;
namespace DeskControl;
public sealed class PerformanceSampler
{
    ulong? previousIdle,previousTotal; long? previousReceived,previousSent; long previousTick;
    public MetricsSnapshot Sample()
    {
        try
        {
            double? cpu=null,receive=null,send=null;
            if(!GetSystemTimes(out var idle,out var kernel,out var user))throw new InvalidOperationException("无法读取 CPU 时间");
            ulong total=kernel+user;
            if(previousTotal is ulong old && total>old && previousIdle is ulong oldIdle && idle>=oldIdle)
                cpu=Math.Clamp(100d*(1-(double)(idle-oldIdle)/(total-old)),0,100);
            previousIdle=idle;previousTotal=total;
            var memory=new MemoryStatus {Length=(uint)Marshal.SizeOf<MemoryStatus>()};
            if(!GlobalMemoryStatusEx(ref memory))throw new InvalidOperationException("无法读取内存");
            long received=0,sent=0;
            foreach(var network in NetworkInterface.GetAllNetworkInterfaces().Where(n=>n.OperationalStatus==OperationalStatus.Up && n.NetworkInterfaceType!=NetworkInterfaceType.Loopback))
            { var stats=network.GetIPStatistics();received+=stats.BytesReceived;sent+=stats.BytesSent; }
            long now=Stopwatch.GetTimestamp(); double seconds=(now-previousTick)/(double)Stopwatch.Frequency;
            if(previousReceived is long rx && previousSent is long tx && seconds>0 && seconds<10 && received>=rx && sent>=tx)
            {receive=(received-rx)/seconds;send=(sent-tx)/seconds;}
            previousReceived=received;previousSent=sent;previousTick=now;
            return new(DateTimeOffset.UtcNow,cpu,memory.TotalPhysical-memory.AvailablePhysical,memory.TotalPhysical,receive,send,null);
        }
        catch(Exception ex){return new(DateTimeOffset.UtcNow,null,0,0,null,null,ex.Message);}
    }
    [StructLayout(LayoutKind.Sequential)]struct MemoryStatus {public uint Length,Load;public ulong TotalPhysical,AvailablePhysical,TotalPage,AvailablePage,TotalVirtual,AvailableVirtual,AvailableExtended;}
    [DllImport("kernel32.dll")]static extern bool GetSystemTimes(out ulong idle,out ulong kernel,out ulong user);
    [DllImport("kernel32.dll")]static extern bool GlobalMemoryStatusEx(ref MemoryStatus memory);
}
