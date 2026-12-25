namespace DeskControl;

public sealed class DeckSession
{
    public static DeckSession Shared {get;}=new(new DeckStore(HostRuntime.DataDirectory));
    readonly DeckStore? store;
    public DeckProfile Profile {get;private set;}
    public string? Error=>store?.LoadError;
    public bool HasSavedFile=>store?.HasSavedFile==true;
    public string? VisiblePageId {get;set;}
    public event Action? Changed;
    public DeckSession(DeckStore? store=null){this.store=store;Profile=store?.Load()??DeckStore.CreateDefault();}
    public void Commit(DeckProfile next,DeckProfile expected)
    {
        if(!ReferenceEquals(Profile,expected))throw new InvalidOperationException("另一个窗口已保存布局。请取消当前编辑并重新载入，避免覆盖。");
        DeckStore.Validate(next);store?.Save(next);Profile=next;Changed?.Invoke();
    }
    public void AdoptUnsaved(DeckProfile next)
    {
        DeckStore.Validate(next);Profile=next;
    }
}
