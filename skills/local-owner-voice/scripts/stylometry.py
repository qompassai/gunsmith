#!/usr/bin/env python3
"""stylometry.py — deterministic stylometric fingerprint for the Owner's prose.

Pure stdlib, no LLM calls, no randomness: same input -> same numbers.
Usage: stylometry.py FILE [FILE...]  -> JSON fingerprint to stdout.
Feature set (all length-normalized):
  * sentence-length distribution (mean/median/stdev, %short, %long)
  * paragraph-length mean/median
  * function-word rates per 1,000 words (fixed 60-word list)
  * punctuation rates per 1,000 words (em dash, semicolon, colon, comma,
    parentheses, question, exclamation, hyphenated compounds)
  * lexical: type-token ratio, % words >=3 syllables, top content words
  * stance: hedge rate, assertion rate, first-person rate (per 1,000)
"""
import json, math, re, statistics, sys
from collections import Counter

LIG = {'ﬁ':'fi','ﬂ':'fl','ﬀ':'ff','ﬃ':'ffi','ﬄ':'ffl','‘':"'",'’':"'",'“':'"','”':'"','–':'-','—':'—'}
FUNCTION_WORDS = """the of and a an in to is are was were be been being for with as by on at from
or and but if then than so such into through during before after above below between under again
further once here there when where why how all any both each few more most other some no nor not
only own same too very can will just should now i we you he she it they them his her its our their
this that these those am have has had having do does did doing would could shall may might must
per via among within without upon toward towards against along across behind beyond plus except
about off over out up down""".split()
HEDGES = """may might could perhaps possibly likely potentially suggests suggest suggested appears
appear seems seem tends tend arguably relatively somewhat frequently often generally typically""".split()
ASSERTIVES = """must necessitates necessitate ensures ensure demonstrates demonstrate clearly
ultimately requires require demands demand establishes establish indeed""".split()

def normalize(t):
    for k, v in LIG.items(): t = t.replace(k, v)
    return t

def tokens(t):
    return re.findall(r"[a-z]+(?:'[a-z]+)?", t.lower())

def sentences(t):
    t = re.sub(r'\s+', ' ', t)
    parts = re.split(r'(?<=[.!?])\s+(?=[A-Z0-9"“])', t)
    return [p.strip() for p in parts if len(p.split()) >= 2]

def syllables(w):
    w = re.sub(r'[^a-z]', '', w)
    if len(w) <= 3: return 1
    n = len(re.findall(r'[aeiouy]+', w))
    if w.endswith('e') and not w.endswith(('le','ee','ye')): n -= 1
    return max(1, n)

def fingerprint(text):
    text = normalize(text)
    toks = tokens(text)
    n = len(toks)
    if n == 0: return {}
    counts = Counter(toks)
    sents = sentences(text)
    slens = [len(tokens(s)) for s in sents]
    paras = [p for p in re.split(r'\n\s*\n', text) if len(p.split()) >= 3]
    plens = [len(tokens(p)) for p in paras]
    per1k = lambda c: round(1000.0 * c / n, 2)
    fw = {w: per1k(counts.get(w, 0)) for w in FUNCTION_WORDS}
    punct = {
        'em_dash': per1k(text.count('—') + text.count(' -- ')),
        'semicolon': per1k(text.count(';')),
        'colon': per1k(text.count(':')),
        'comma': per1k(text.count(',')),
        'paren_open': per1k(text.count('(')),
        'question': per1k(text.count('?')),
        'exclaim': per1k(text.count('!')),
        'hyphenated_compounds': per1k(sum(1 for w in re.findall(r"[A-Za-z]+-[A-Za-z]+", text))),
    }
    content = Counter(w for w in toks if w not in FUNCTION_WORDS and len(w) > 2)
    return {
        'words': n,
        'sentences': len(sents),
        'sent_len_mean': round(statistics.mean(slens), 2) if slens else 0,
        'sent_len_median': round(statistics.median(slens), 2) if slens else 0,
        'sent_len_stdev': round(statistics.pstdev(slens), 2) if len(slens) > 1 else 0,
        'sent_pct_short_le10': round(100.0 * sum(1 for x in slens if x <= 10) / len(slens), 1) if slens else 0,
        'sent_pct_long_ge30': round(100.0 * sum(1 for x in slens if x >= 30) / len(slens), 1) if slens else 0,
        'para_len_mean': round(statistics.mean(plens), 1) if plens else 0,
        'para_len_median': round(statistics.median(plens), 1) if plens else 0,
        'function_words_per1k': fw,
        'punct_per1k': punct,
        'type_token_ratio': round(len(counts) / n, 3),
        'pct_words_3plus_syll': round(100.0 * sum(1 for w in toks if syllables(w) >= 3) / n, 1),
        'hedges_per1k': per1k(sum(counts.get(w, 0) for w in HEDGES)),
        'assertives_per1k': per1k(sum(counts.get(w, 0) for w in ASSERTIVES)),
        'first_person_per1k': per1k(sum(counts.get(w, 0) for w in ('i', 'we', 'our', 'us'))),
        'we_per1k': per1k(counts.get('we', 0)),
        'top_content_words': content.most_common(25),
    }

if __name__ == '__main__':
    out = {}
    for path in sys.argv[1:]:
        out[path] = fingerprint(open(path, encoding='utf-8').read())
    print(json.dumps(out, indent=1))
