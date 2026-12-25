using System.Text.Json;
namespace DeskControl;
public sealed class WorkflowAdapter : IDeviceAdapter, IPerformanceSource
{
    readonly IDeviceAdapter inner;
    readonly Action<SavedAction> launch;
    readonly string path;
    WorkflowProfile profile=new(1,[],[]);
    string? loadError;
    public WorkflowAdapter(IDeviceAdapter inner,string directory,Action<SavedAction> launch)
    {
        this.inner=inner;this.launch=launch;path=Path.Combine(directory,"workflows.json");
        try
        {
            if(File.Exists(path))
            {
                profile=JsonSerializer.Deserialize<WorkflowProfile>(File.ReadAllText(path))!;
                if(profile==null || profile.Version!=1 || profile.Actions==null || profile.Scenes==null)throw new InvalidDataException("工作流配置版本无效");
                foreach(var a in profile.Actions)ValidateAction(a);
                foreach(var s in profile.Scenes)ValidateScene(s);
            }
        }
        catch(Exception ex){profile=new(1,[],[]);loadError=ex.Message;}
    }
    public async Task<DeviceState> Read()
    {
        var state=await inner.Read();
        return state with { Actions=profile.Actions.ToList(),Scenes=profile.Scenes.ToList(),WorkflowError=loadError };
    }
    public MetricsSnapshot Sample()=>inner is IPerformanceSource source?source.Sample():new(DateTimeOffset.UtcNow,null,0,0,null,null,"不支持监控");
    public async Task<double?> Execute(Command c)
    {
        switch(c.Type)
        {
            case "action.save":
                ValidateAction(c.Action!);
                Save(profile with { Actions=profile.Actions.Where(a=>a.Id!=c.Action!.Id).Append(c.Action!).ToList() });return null;
            case "action.delete":Save(profile with { Actions=profile.Actions.Where(a=>a.Id!=c.ResourceId).ToList() });return null;
            case "action.run":
                var a=profile.Actions.SingleOrDefault(a=>a.Id==c.ResourceId)??throw new InvalidOperationException("快捷操作不存在");launch(a);return null;
            case "scene.save":ValidateScene(c.Scene!);Save(profile with { Scenes=profile.Scenes.Where(s=>s.Id!=c.Scene!.Id).Append(c.Scene!).ToList() });return null;
            case "scene.delete":Save(profile with { Scenes=profile.Scenes.Where(s=>s.Id!=c.ResourceId).ToList() });return null;
            case "scene.run":
                var scene=profile.Scenes.SingleOrDefault(s=>s.Id==c.ResourceId)??throw new InvalidOperationException("场景不存在");
                int completed=0; var elapsed=System.Diagnostics.Stopwatch.StartNew();
                foreach(var step in scene.Steps)
                {
                    try
                    {
                        if(elapsed.Elapsed>TimeSpan.FromSeconds(12))throw new TimeoutException("场景超过执行时间预算");
                        if(step.Type=="action.run")
                        {var action=profile.Actions.SingleOrDefault(a=>a.Id==step.ResourceId)??throw new InvalidOperationException("快捷操作不存在");launch(action);}
                        else await inner.Execute(new(Guid.NewGuid().ToString(),step.Type,step.ResourceId,step.Value));
                        completed++;
                    }
                    catch(Exception ex){throw new InvalidOperationException($"场景已完成 {completed}/{scene.Steps.Count} 步；第 {completed+1} 步失败：{ex.Message}。已停止后续动作，未回滚。");}
                }
                return completed;
            default:return await inner.Execute(c);
        }
    }
    void Save(WorkflowProfile next)
    {
        if(loadError!=null)throw new InvalidDataException("原工作流配置损坏，保留原文件，禁止覆盖");
        if(next.Actions.Count>100 || next.Scenes.Count>100)throw new InvalidDataException("最多保存 100 个快捷操作和 100 个场景");
        Directory.CreateDirectory(Path.GetDirectoryName(path)!);
        var temp=path+".tmp";
        try{File.WriteAllText(temp,JsonSerializer.Serialize(next));File.Move(temp,path,true);profile=next;}
        finally{if(File.Exists(temp))File.Delete(temp);}
    }
    public static void ValidateAction(SavedAction a)
    {
        if(a==null || !Guid.TryParse(a.Id,out _) || string.IsNullOrWhiteSpace(a.Name) || a.Name.Length>100 || string.IsNullOrWhiteSpace(a.Target) || a.Target.Length>2048)throw new InvalidDataException("快捷操作参数无效");
        if(a.Shortcut!=null && (a.Shortcut.Length>100 || !Path.IsPathFullyQualified(a.Target) || !a.Target.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)))throw new InvalidDataException("快捷键必须指定本地 exe 程序");
        if(Uri.TryCreate(a.Target,UriKind.Absolute,out var uri) && uri.Scheme is "https" or "http")return;
        if(!Path.IsPathFullyQualified(a.Target))throw new InvalidDataException("请选择完整本地路径或 http/https 网址");
    }
    public static void ValidateScene(SavedScene s)
    {
        if(s==null || !Guid.TryParse(s.Id,out _) || string.IsNullOrWhiteSpace(s.Name) || s.Name.Length>100 || s.Steps==null || s.Steps.Count is <1 or >12)throw new InvalidDataException("场景需要名称及 1–12 个动作");
        foreach(var step in s.Steps)
        {
            if(step==null)throw new InvalidDataException("空动作");
            if(step.Type is "audio.volume.set" or "audio.input.volume.set" or "display.brightness.set" or "display.sdrWhiteLevel.set")
            {if(step.Value is not double v || !double.IsFinite(v) || v<0 || v>100)throw new InvalidDataException("场景数值超出范围");}
            else if(step.Type is "audio.mute.set" or "audio.input.mute.set")
            {if(step.Value is not (0 or 1))throw new InvalidDataException("静音值无效");}
            else if(step.Type is not ("audio.output.set" or "audio.input.set" or "action.run"))throw new InvalidDataException("场景动作不受支持");
            if(step.Type is "display.brightness.set" or "display.sdrWhiteLevel.set" or "audio.output.set" or "audio.input.set" or "action.run")
                if(string.IsNullOrWhiteSpace(step.ResourceId))throw new InvalidDataException("场景设备/快捷操作缺失");
        }
    }
    public void Dispose()=>inner.Dispose();
}
