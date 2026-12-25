using System.Text.Json;
namespace DeskControl;
public sealed class ConfigurationStore(string directory, string windowKey = "main")
{
    public string? LoadError { get; private set; }
    string FilePath => Path.Combine(directory, windowKey == "main" ? "window.json" :
        windowKey.Length <= 40 && windowKey.All(c => char.IsAsciiLetterOrDigit(c) || c == '-')
            ? "window-" + windowKey + ".json" : throw new InvalidDataException("无效窗口标识"));
    public WindowSettings Load(WindowSettings? defaults = null)
    {
        try { if (!File.Exists(FilePath)) return defaults ?? new(); var value = JsonSerializer.Deserialize<WindowSettings>(File.ReadAllText(FilePath))!; Validate(value); return value; }
        catch (Exception ex) { LoadError = ex.Message; return new(); }
    }
    public void Save(WindowSettings value)
    {
        if (LoadError != null) throw new InvalidDataException("原配置损坏或版本不兼容，已保留原文件；请先备份并移开该文件");
        Validate(value); Directory.CreateDirectory(directory);
        var temporary = FilePath + "." + Guid.NewGuid().ToString("N") + ".tmp";
        try { File.WriteAllText(temporary,JsonSerializer.Serialize(value)); File.Move(temporary,FilePath,true); }
        finally { if (File.Exists(temporary)) File.Delete(temporary); }
    }
    static void Validate(WindowSettings s)
    {
        if (s == null || s.Version != 1 || !double.IsFinite(s.Left) || !double.IsFinite(s.Top) || !double.IsFinite(s.Width) || !double.IsFinite(s.Height) || s.Width < 380 || s.Width > 16000 || s.Height < 360 || s.Height > 16000 || s.Page < 0 || s.Page > 5 || s.Zone < 0 || s.Zone > 5) throw new InvalidDataException("窗口配置无效或版本不兼容");
    }
}
