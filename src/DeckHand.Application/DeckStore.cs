using System.Text.Json;
namespace DeckHand;

public sealed class DeckStore(string directory)
{
    public static readonly string[] Kinds=["output-volume","input-volume","audio-device","audio-cycle","display-brightness","display-sdr","action","scene","bluetooth","clock","performance","note"];
    public string? LoadError {get;private set;}
    public bool HasSavedFile {get;private set;}
    public static int ColumnsOf(DeckProfile profile,DeckPage page)=>page.Columns is int c && c is >=2 and <=6?c:profile.Columns;
    public static (int Width,int Height) DefaultSize(string kind)=>kind switch
    {
        "output-volume" or "input-volume" or "display-brightness" or "display-sdr"=>(2,2),
        "clock" or "performance" or "note"=>(2,1),
        _=>(2,1)
    };
    public static DeckProfile CreateDefault()
    {
        string main=Guid.NewGuid().ToString();
        return new(1,main,4,[new(Guid.NewGuid().ToString(),"快捷",-1,[]),new(main,"主页",0,[
            new(Guid.NewGuid().ToString(),"output-volume","声音",0,0,2,2),
            new(Guid.NewGuid().ToString(),"clock","此刻",2,0,2,1),
            new(Guid.NewGuid().ToString(),"note","开始定制",2,1,2,1,Text:"点击「编辑布局」添加模块，拖动标题调整位置。")]),new(Guid.NewGuid().ToString(),"设备",1,[])]);
    }
    public static DeckProfile CreateFromDevices(DeviceState state)
    {
        string homeId=Guid.NewGuid().ToString(),quickId=Guid.NewGuid().ToString(),extraId=Guid.NewGuid().ToString();
        var page=new DeckPage(homeId,"主页",0,[]);
        void Add(string kind,string title,int width,int height,string? target=null)
        {
            var space=FindSpace(page,4,width,height);if(space==null)return;
            page=page with {Widgets=[..page.Widgets,new(Guid.NewGuid().ToString(),kind,title,space.Value.X,space.Value.Y,width,height,target)]};
        }
        Add("output-volume","声音",2,2);
        Add("clock","此刻",2,1);
        Add("performance","负载",2,1);
        foreach(var display in state.Displays)
        {
            if(display.BrightnessSupported)Add("display-brightness",display.Name,2,2,display.Id);
            if(display.Color.Mode=="HDR")Add("display-sdr",display.Name+" SDR",2,1,display.Id);
        }
        foreach(var phone in state.Bluetooth)Add("bluetooth",phone.Name,2,1,phone.Id);
        return new(1,homeId,4,[new(quickId,"快捷",-1,[]),page,new(extraId,"设备",1,[])]);
    }
    public DeckProfile Load()
    {
        try
        {
            var path=Path.Combine(directory,"deck.json");
            if(!File.Exists(path)){HasSavedFile=false;return CreateDefault();}
            HasSavedFile=true;
            var result=JsonSerializer.Deserialize<DeckProfile>(File.ReadAllText(path))!;Validate(result);return result;
        }
        catch(Exception ex){HasSavedFile=true;LoadError=ex.Message;return CreateDefault();}
    }
    public void Save(DeckProfile profile)
    {
        if(LoadError!=null)throw new InvalidDataException("主页配置损坏，已保留原文件；请备份并移开 deck.json 后再保存。");
        Validate(profile);Directory.CreateDirectory(directory);
        string path=Path.Combine(directory,"deck.json"),temporary=path+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{File.WriteAllText(temporary,JsonSerializer.Serialize(profile,new JsonSerializerOptions{WriteIndented=true}));File.Move(temporary,path,true);HasSavedFile=true;}
        finally{if(File.Exists(temporary))File.Delete(temporary);}
    }
    public static void Validate(DeckProfile p)
    {
        if(p==null || p.Version!=1 || p.Columns is <2 or >6 || p.Pages==null || p.Pages.Count is <1 or >15)throw new InvalidDataException("主页配置版本或页面数量无效。");
        var ids=new HashSet<string>();var positions=new HashSet<int>();
        foreach(var page in p.Pages)
        {
            if(page==null || !Guid.TryParse(page.Id,out _) || !ids.Add(page.Id) || string.IsNullOrWhiteSpace(page.Name) || page.Name.Length>40 || page.Position is <-99 or >99 || !positions.Add(page.Position) || page.Widgets==null || page.Widgets.Count>40)throw new InvalidDataException("页面名称、顺序或标识无效；位置编号不能重复。");
            if(page.Columns is int pageColumns && (pageColumns<2 || pageColumns>6))throw new InvalidDataException("页面列数无效。");
            int columns=ColumnsOf(p,page);
            foreach(var w in page.Widgets)
            {
                if(w==null || !Guid.TryParse(w.Id,out _) || !ids.Add(w.Id) || !Kinds.Contains(w.Kind) || string.IsNullOrWhiteSpace(w.Title) || w.Title.Length>60 || w.Text?.Length>500 || w.Target?.Length>2048 || !new[]{"mint","blue","violet","amber"}.Contains(w.Accent) || w.Width<1 || w.Width>columns || w.Height is <1 or >6 || w.X<0 || w.X>=columns || w.Y is <0 or >23 || w.X+w.Width>columns || w.Y+w.Height>24)throw new InvalidDataException("模块内容或尺寸无效。");
                if(page.Widgets.Any(other=>other!=w && Intersects(w,other)))throw new InvalidDataException("模块位置重叠，请移动到空白位置。");
            }
        }
        if(!p.Pages.Any(page=>page.Id==p.HomePageId))throw new InvalidDataException("默认主页不存在。");
    }
    static bool Intersects(DeckWidget a,DeckWidget b)=>a.X<b.X+b.Width && a.X+a.Width>b.X && a.Y<b.Y+b.Height && a.Y+a.Height>b.Y;
    public static (int X,int Y)? FindSpace(DeckPage page,int columns,int width,int height)
    {
        if(columns is <2 or >6 || width<1 || width>columns || height is <1 or >6)throw new InvalidDataException("网格尺寸无效。");
        for(int y=0;y<=24-height;y++)for(int x=0;x<=columns-width;x++)
            if(!page.Widgets.Any(w=>Intersects(new("","","",x,y,width,height),w)))return(x,y);
        return null;
    }
    public static DeckProfile UpdateWidget(DeckProfile profile,string pageId,DeckWidget widget)
    {
        var page=profile.Pages.Single(p=>p.Id==pageId);
        var widgets=page.Widgets.Where(w=>w.Id!=widget.Id).Append(widget).ToList();
        var updated=profile with {Pages=profile.Pages.Select(p=>p.Id==pageId?p with {Widgets=widgets}:p).ToList()};Validate(updated);return updated;
    }
    public static DeckProfile RemoveWidget(DeckProfile profile,string pageId,string widgetId)
    {
        var updated=profile with {Pages=profile.Pages.Select(p=>p.Id==pageId?p with {Widgets=p.Widgets.Where(w=>w.Id!=widgetId).ToList()}:p).ToList()};Validate(updated);return updated;
    }
}
