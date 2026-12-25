using System.Runtime.InteropServices;
namespace DeskControl;
static class WindowPlacement
{
    public static void Place(IntPtr window,int zone)
    {
        var info=new MonitorInfo { Size=Marshal.SizeOf<MonitorInfo>() };
        if(!GetMonitorInfo(MonitorFromWindow(window,2),ref info))return;
        var r=info.Work; int width=r.Right-r.Left,height=r.Bottom-r.Top;
        if(zone==5) { /* 工作区全屏 */ }
        else if(zone<=2) { if(zone==2)r.Top+=height/2; height=zone==2?height-height/2:height/2; }
        else { if(zone==4)r.Left+=width/2; width=zone==4?width-width/2:width/2; }
        SetWindowPos(window,IntPtr.Zero,r.Left,r.Top,width,height,0x14);
    }
    public static void EnsureVisible(IntPtr window)
    {
        if(MonitorFromWindow(window,0)!=IntPtr.Zero)return;
        var info=new MonitorInfo { Size=Marshal.SizeOf<MonitorInfo>() };
        if(GetMonitorInfo(MonitorFromWindow(window,2),ref info))SetWindowPos(window,IntPtr.Zero,info.Work.Left,info.Work.Top,0,0,0x15);
    }
    [StructLayout(LayoutKind.Sequential)]struct Rect { public int Left,Top,Right,Bottom; }
    [StructLayout(LayoutKind.Sequential)]struct MonitorInfo { public int Size;public Rect Monitor,Work;public uint Flags; }
    [DllImport("user32.dll")]static extern IntPtr MonitorFromWindow(IntPtr window,uint flags);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern bool GetMonitorInfo(IntPtr monitor,ref MonitorInfo info);
    [DllImport("user32.dll")]static extern bool SetWindowPos(IntPtr window,IntPtr after,int x,int y,int width,int height,uint flags);
}
