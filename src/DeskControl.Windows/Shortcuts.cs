using System.Diagnostics;
using System.Runtime.InteropServices;
namespace DeskControl;
public static class Shortcuts
{
    public static void Execute(SavedAction action)
    {
        if(action.Shortcut==null)
        {
            if(!(Uri.TryCreate(action.Target,UriKind.Absolute,out var uri) && uri.Scheme is "http" or "https") && !File.Exists(action.Target) && !Directory.Exists(action.Target))throw new FileNotFoundException("快捷操作目标不存在");
            Process.Start(new ProcessStartInfo(action.Target){UseShellExecute=true});return;
        }
        var keys=Parse(action.Shortcut);
        IntPtr window=IntPtr.Zero;
        foreach(var process in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(action.Target)))
        {
            using(process)
            {
                try {if(string.Equals(process.MainModule?.FileName,action.Target,StringComparison.OrdinalIgnoreCase) && process.MainWindowHandle!=IntPtr.Zero){window=process.MainWindowHandle;break;}}
                catch(System.ComponentModel.Win32Exception) { }
                catch(InvalidOperationException) { }
            }
        }
        if(window==IntPtr.Zero)throw new InvalidOperationException("目标程序尚未运行或没有可用窗口");
        ShowWindow(window,9);SetForegroundWindow(window);
        Thread.Sleep(80);
        if(GetForegroundWindow()!=window)throw new InvalidOperationException("FOCUS_DENIED：无法激活目标窗口，未发送快捷键");
        var input=keys.Select(k=>new Input{Type=1,Key=k}).Concat(keys.Reverse().Select(k=>new Input{Type=1,Key=k,Flags=2})).ToArray();
        if(SendInput((uint)input.Length,input,Marshal.SizeOf<Input>())!=input.Length)
        {
            var release=keys.Reverse().Select(k=>new Input{Type=1,Key=k,Flags=2}).ToArray();SendInput((uint)release.Length,release,Marshal.SizeOf<Input>());
            throw new InvalidOperationException("快捷键发送未确认，目标可能需要更高权限");
        }
    }
    public static ushort[] Parse(string text)
    {
        var result=new List<ushort>();
        foreach(var token in text.Split('+',StringSplitOptions.TrimEntries))
        {
            string key=token.ToUpperInvariant();
            ushort code=key switch {"CTRL"=>0x11,"ALT"=>0x12,"SHIFT"=>0x10,"WIN"=>0x5B,"ENTER"=>0x0D,"SPACE"=>0x20,"ESC"=>0x1B,"TAB"=>0x09,"DELETE"=>0x2E,_=>0};
            if(code==0 && key.Length==1 && char.IsAsciiLetterOrDigit(key[0]))code=key[0];
            if(code==0 && key.StartsWith('F') && int.TryParse(key[1..],out int number) && number is >=1 and <=24)code=(ushort)(0x70+number-1);
            if(code==0 || result.Contains(code))throw new InvalidDataException("无效或重复快捷键："+token);
            result.Add(code);
        }
        if(result.Count is <1 or >5 || result[^1] is 0x11 or 0x12 or 0x10 or 0x5B)throw new InvalidDataException("快捷键必须以普通按键结束");
        if(result.Take(result.Count-1).Any(k=>k is not (0x11 or 0x12 or 0x10 or 0x5B)))throw new InvalidDataException("请使用修饰键加一个普通按键");
        return result.ToArray();
    }
    [StructLayout(LayoutKind.Explicit,Size=40)]struct Input { [FieldOffset(0)]public uint Type;[FieldOffset(8)]public ushort Key;[FieldOffset(12)]public uint Flags; }
    [DllImport("user32.dll")]static extern uint SendInput(uint count,Input[] inputs,int size);
    [DllImport("user32.dll")]static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")]static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]static extern bool ShowWindow(IntPtr window,int show);
}
