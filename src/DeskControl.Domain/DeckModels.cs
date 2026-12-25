namespace DeskControl;

public record DeckWidget(string Id,string Kind,string Title,int X,int Y,int Width,int Height,string? Target=null,string? Text=null,string Accent="mint");
public record DeckPage(string Id,string Name,int Position,List<DeckWidget> Widgets,int? Columns=null);
public record DeckProfile(int Version,string HomePageId,int Columns,List<DeckPage> Pages);
