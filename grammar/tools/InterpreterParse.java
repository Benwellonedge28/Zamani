/*
 * Parses Zamani files with the ANTLR ParserInterpreter, loading the parser
 * from Zamani.interp, so the generated parser class (too large for javac)
 * is not needed. Only the generated lexer is compiled. See README.md.
 *
 *   -Dmode=SLL  SLL prediction only (fast, may report false errors)
 *   -Dmode=LL   full-context prediction only
 *   (default)   SLL, falling back to LL when SLL fails
 *   -Dtree=true print the parse tree; -Dprof=true print the slowest decisions
 */
import org.antlr.v4.runtime.*;
import org.antlr.v4.runtime.atn.*;
import org.antlr.v4.runtime.tree.*;
import java.nio.file.*;
import java.util.*;
public class InterpreterParse {
  static List<String> section(List<String> L, String h){
    List<String> out=new ArrayList<>(); int i=L.indexOf(h)+1;
    while(i<L.size() && !L.get(i).isEmpty()){ out.add(L.get(i)); i++; } return out; }
  public static void main(String[] a) throws Exception {
    List<String> L=Files.readAllLines(Paths.get(a[0]));
    List<String> lits=section(L,"token literal names:"), syms=section(L,"token symbolic names:"), rules=section(L,"rule names:");
    String atnLine=L.get(L.indexOf("atn:")+1);
    String[] parts=atnLine.substring(1,atnLine.length()-1).split(", ");
    int[] data=new int[parts.length]; for(int i=0;i<parts.length;i++) data[i]=Integer.parseInt(parts[i]);
    ATN atn=new ATNDeserializer().deserialize(data);
    String[] litA=new String[lits.size()], symA=new String[syms.size()];
    for(int i=0;i<lits.size();i++) litA[i]=lits.get(i).equals("null")?null:lits.get(i);
    for(int i=0;i<syms.size();i++) symA[i]=syms.get(i).equals("null")?null:syms.get(i);
    Vocabulary voc=new VocabularyImpl(litA,symA);
    String start=a[1]; boolean tree=Boolean.getBoolean("tree"); boolean prof=Boolean.getBoolean("prof"); String forceMode=System.getProperty("mode","");
    for(int f=2; f<a.length; f++){
      long t0=System.currentTimeMillis();
      ZamaniLexer lx=new ZamaniLexer(CharStreams.fromPath(Paths.get(a[f])));
      CommonTokenStream ts=new CommonTokenStream(lx); ts.fill();
      ParserInterpreter p=new ParserInterpreter("Zamani",voc,rules,atn,ts); if(prof) p.setProfile(true);
      final List<String> errs=new ArrayList<>();
      p.removeErrorListeners();
      p.addErrorListener(new BaseErrorListener(){ public void syntaxError(Recognizer<?,?> r,Object o,int l,int c,String m,RecognitionException e){ errs.add(l+":"+c+" "+m.replace("\n","\\n")); }});
      p.getInterpreter().setPredictionMode(PredictionMode.SLL);
      ParseTree t; String mode="SLL";
      if(forceMode.equals("SLL")) { t=p.parse(rules.indexOf(start)); mode="SLL-only"; }
      else if(forceMode.equals("LL")) { p.getInterpreter().setPredictionMode(PredictionMode.LL); t=p.parse(rules.indexOf(start)); mode="LL-only"; }
      else {
      p.setErrorHandler(new BailErrorStrategy());
      try { t=p.parse(rules.indexOf(start)); }
      catch(RuntimeException e){
        ts.seek(0); p.reset(); errs.clear(); mode="LL";
        p.setErrorHandler(new DefaultErrorStrategy());
        p.getInterpreter().setPredictionMode(PredictionMode.LL);
        t=p.parse(rules.indexOf(start));
      }
      }
      long dt=System.currentTimeMillis()-t0;
      System.out.println("== "+a[f]+" mode="+mode+" errors="+errs.size()+" ms="+dt);
      for(int i=0;i<Math.min(errs.size(),8);i++) System.out.println("   "+errs.get(i));
      if(tree) System.out.println(t.toStringTree(p));
      if(prof){
        DecisionInfo[] di=p.getParseInfo().getDecisionInfo();
        java.util.Arrays.sort(di,(x,y)->Long.compare(y.timeInPrediction,x.timeInPrediction));
        for(int i=0;i<Math.min(12,di.length);i++){ DecisionInfo d=di[i]; if(d.invocations==0) break;
          System.out.println("   dec "+d.decision+" rule="+rules.get(atn.decisionToState.get(d.decision).ruleIndex)+" ms="+d.timeInPrediction/1000000+" inv="+d.invocations+" SLLmaxLook="+d.SLL_MaxLook+" LLmaxLook="+d.LL_MaxLook+" LLfallback="+d.LL_Fallback+" amb="+d.ambiguities.size()); }
      }
    }
  }
}
