"""Build a two-column PDF from a note: python tools/build_pdf.py papers/agent-undo.md

Needs xelatex and pdftoppm (both come with MiKTeX) and the Windows fonts. The note is the only source:
this writes papers/<name>.pdf and refreshes the PNG of each figure from its .tex file.
It supports only the Markdown used in the notes, not all of Markdown.
"""
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

PACKAGES = r"""\usepackage{fontspec}
\usepackage{amsmath,tikz}
\setmainfont{Times New Roman}
\setmonofont[Scale=.85]{Consolas}
\usetikzlibrary{arrows.meta}
% Shared figure style. Blue, orange and aqua pass a colour-blind check; always label them too.
\newfontfamily\figfont{Arial}
\definecolor{ink}{HTML}{191919}
\definecolor{soft}{HTML}{5F6670}
\definecolor{rule}{HTML}{C9CED6}
\definecolor{panel}{HTML}{F4F6F9}
\definecolor{blue}{HTML}{257DE0}
\definecolor{orange}{HTML}{F47230}
\definecolor{aqua}{HTML}{00B894}
\tikzset{
  fig/.style={font=\figfont\footnotesize,text=ink,line cap=round,>={Stealth[length=5pt,width=4.5pt]}},
  line/.style={text height=1.5ex,text depth=.3ex},
  head/.style={line,font=\figfont\footnotesize\bfseries,text=ink},
  sub/.style={line,font=\figfont\scriptsize,text=soft},
  box/.style={draw=rule,fill=white,line width=.8pt,rounded corners=3pt,align=center,inner sep=5pt},
  flow/.style={->,draw=soft,line width=.9pt},
  tag/.style={fill=white,inner sep=1.5pt,font=\figfont\scriptsize,text=ink}}
"""
SPECIAL = {"\\": r"\textbackslash{}", "&": r"\&", "%": r"\%", "#": r"\#", "_": r"\_",
           "{": r"\{", "}": r"\}", "~": r"\textasciitilde{}", "^": r"\textasciicircum{}",
           "$": r"\$", "<": r"\textless{}", ">": r"\textgreater{}", "|": r"\textbar{}"}
INLINE = re.compile(r"`([^`]+)`|(\$[^$]+\$)|\[([^\]]+)\]\(([^)]+)\)|\*\*(.+?)\*\*|\*(.+?)\*")


def esc(s):
    s = "".join(SPECIAL.get(c, c) for c in s)
    return re.sub(r'"([^"]*)"', r"``\1''", s)


def inline(s):
    out, pos = [], 0
    for m in INLINE.finditer(s):
        out.append(esc(s[pos:m.start()]))
        code, math, text, url, bold, ital = m.groups()
        if code:
            out.append(r"\texttt{%s}" % esc(code))
        elif math:
            out.append(math)
        elif text:
            web = url.startswith("http")
            out.append(r"\href{%s}{%s}" % (url.replace("%", r"\%").replace("#", r"\#"), inline(text))
                       if web else inline(text))
        elif bold:
            out.append(r"\textbf{%s}" % inline(bold))
        else:
            out.append(r"\emph{%s}" % inline(ital))
        pos = m.end()
    return "".join(out) + esc(s[pos:])


def table(rows):
    cells = [[c.strip() for c in r.strip().strip("|").split("|")] for r in rows]
    cells.pop(1)
    short = [max(len(r[i]) for r in cells) <= 14 for i in range(len(cells[0]))]
    if all(short):
        short[0] = False
    spec = "".join("l" if s else r">{\raggedright\arraybackslash}X" for s in short)
    body = [" & ".join(inline(c) for c in r) + r" \\" for r in cells]
    return "\n".join([r"\par\medskip\noindent{\small\begin{tabularx}{\columnwidth}{@{}%s@{}}\toprule" % spec,
                      body[0], r"\midrule", *body[1:], r"\bottomrule\end{tabularx}}\par\medskip"])


def figure(alt, src):
    return "\n".join([r"\begin{figure}[htbp]\centering", r"\resizebox{\columnwidth}{!}{%",
                      src.read_text(encoding="utf-8").strip() + "}", r"\caption{%s}\end{figure}" % inline(alt)])


def items(lines):
    """Bulleted or numbered lists, nested one level with two spaces."""
    out, stack = [], []
    for ln in lines:
        m = re.match(r"( *)(-|\d+\.) (.*)", ln)
        depth = len(m[1]) // 2 + 1
        env = "itemize" if m[2] == "-" else "enumerate"
        while len(stack) > depth:
            out.append(r"\end{%s}" % stack.pop())
        if len(stack) < depth:
            stack.append(env)
            out.append(r"\begin{%s}" % env)
        out.append(r"\item " + inline(m[3]))
    while stack:
        out.append(r"\end{%s}" % stack.pop())
    return "\n".join(out)


def convert(md, folder):
    md = re.sub(r"<!--.*?-->", "", md, flags=re.S)
    lines, body, answers = md.split("\n"), [], []
    title = section = question = ""
    i = 0
    while i < len(lines):
        ln = lines[i]
        if not ln.strip():
            body.append("")
        elif ln.startswith("```"):
            end = lines.index("```", i + 1)
            body += [r"\begin{minipage}{\columnwidth}\begin{lstlisting}", *lines[i + 1:end],
                     r"\end{lstlisting}\end{minipage}"]
            i = end
        elif ln.startswith("# "):
            title = ln[2:]
        elif ln.startswith("## "):
            if section == "In one minute":
                body.append(r"\end{quote}")
            section = ln[3:]
            if section == "In one minute":
                body.append(r"\begin{center}\textbf{In one minute}\end{center}\begin{quote}\small")
            else:
                body.append(r"\section*{%s}" % inline(section))
        elif ln.startswith("### "):
            body.append(r"\subsection*{%s}" % inline(ln[4:]))
        elif ln.startswith("<details>"):
            end = lines.index("</details>", i)
            answers.append(r"\textbf{%s.} %s\par" % (question, inline(" ".join(x for x in lines[i + 1:end] if x))))
            i = end
        elif ln.startswith("!["):
            alt, path = re.match(r"!\[(.*)\]\((.*)\)", ln).groups()
            body.append(figure(alt, (folder / path).with_suffix(".tex")))
        elif ln.startswith("$$"):
            body.append(r"\[\begin{gathered}%s\end{gathered}\]" % ln.strip("$"))
        elif ln.startswith("|"):
            end = next(k for k in range(i, len(lines) + 1) if k == len(lines) or not lines[k].startswith("|"))
            body.append(table(lines[i:end]))
            i = end - 1
        elif re.match(r" *(-|\d+\.) ", ln):
            end = next(k for k in range(i, len(lines) + 1)
                       if k == len(lines) or not re.match(r" *(-|\d+\.) ", lines[k]))
            body.append(items(lines[i:end]))
            i = end - 1
        else:
            m = re.match(r"\*\*(Q\d+)\.\*\*", ln)
            question = m[1] if m else question
            after = next((x for x in lines[i + 1:] if x.strip()), "")
            # A lead-in stays whole, and with the table, list or code after it.
            lead = ln.endswith(("**", ":", ")")) and re.match(r"\||```| *(-|\d+\.) ", after)
            body.append(r"{\interlinepenalty=10000 %s\par}\nopagebreak" % inline(ln) if lead else inline(ln))
        i += 1
    if answers:
        body += [r"\section*{Quiz answers}", *answers]
    return title, "\n".join(body)


def latex(tex, workdir, name):
    (workdir / f"{name}.tex").write_text(tex, encoding="utf-8")
    r = subprocess.run(["xelatex", "-disable-installer", "-interaction=nonstopmode", "-halt-on-error", f"{name}.tex"],
                       cwd=workdir, capture_output=True, text=True, errors="replace", timeout=90)
    if r.returncode:
        sys.exit(r.stdout[-3000:])
    for warning in re.findall(r"Overfull \\hbox.*", r.stdout):
        print("warning:", warning)
    return workdir / f"{name}.pdf"


def main(note):
    note = Path(note).resolve()
    title, body = convert(note.read_text(encoding="utf-8"), note.parent)
    doc = "\n".join([
        r"\documentclass[10pt,twocolumn,letterpaper]{article}", PACKAGES,
        r"\usepackage[margin=0.75in,columnsep=0.33in]{geometry}",
        r"\usepackage{booktabs,tabularx,listings,enumitem,titlesec,microtype}",
        r"\usepackage[hidelinks]{hyperref}",
        r"\titleformat*{\section}{\large\bfseries\centering}\titleformat*{\subsection}{\normalsize\bfseries}",
        r"\setlist{nosep,leftmargin=1.3em}\setlength{\parindent}{0pt}\setlength{\parskip}{4pt}",
        r"\lstset{basicstyle=\ttfamily\scriptsize,columns=fullflexible,keepspaces=true,frame=lines,showstringspaces=false}",
        r"\title{\vspace{-2em}\bfseries\Large Study Note\\[4pt]%s}" % inline(title),
        r"\author{Dryad knowledge base\\\small\url{https://github.com/tausil/Dryad}}\date{}",
        r"\raggedbottom\begin{document}\maketitle", body, r"\end{document}"])
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        def draw(src):
            fig = "\n".join([r"\documentclass[border=6pt]{standalone}", PACKAGES, r"\begin{document}",
                             src.read_text(encoding="utf-8"), r"\end{document}"])
            pdf = latex(fig, tmp, src.stem)
            subprocess.run(["pdftoppm", "-png", "-r", "200", "-singlefile", str(pdf),
                            str(src.with_suffix(""))], check=True)

        out = note.with_suffix(".pdf")
        figures = sorted((note.parent / "figures" / note.stem).glob("*.tex"))
        # One at a time: MiKTeX can crash when several LaTeX processes start together.
        for src in figures:
            png = src.with_suffix(".png")
            if not png.exists() or png.stat().st_mtime < src.stat().st_mtime:
                draw(src)
        shutil.copy(latex(doc, tmp, "note"), out)
        print("wrote", out)


if __name__ == "__main__":
    main(sys.argv[1])
