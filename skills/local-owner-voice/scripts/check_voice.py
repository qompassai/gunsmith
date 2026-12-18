#!/usr/bin/env python3
"""check_voice.py — score a draft's stylometric distance from the Owner's
corpus fingerprint. Deterministic (pure stdlib counting, no LLM calls).

Usage: check_voice.py DRAFT.txt [--fingerprint references/fingerprint.json]
Prints a verdict block: delta (mean |z| over 45 features vs the corpus
reference), verdict CLOSE / DRIFTING / OFF-VOICE using the bands calibrated
by leave-one-out deltas among the corpus pieces, and the top features
pulling the draft away from the fingerprint."""
import argparse, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stylometry import fingerprint

def feature_vector(fp, feats):
    vec = {}
    p = fp['punct_per1k']
    base = {
        'punct:em_dash': p['em_dash'], 'punct:semicolon': p['semicolon'],
        'punct:colon': p['colon'], 'punct:comma': p['comma'],
        'punct:paren_open': p['paren_open'], 'punct:question': p['question'],
        'punct:hyphenated_compounds': p['hyphenated_compounds'],
        'sent_len_mean': fp['sent_len_mean'], 'sent_len_median': fp['sent_len_median'],
        'sent_pct_short_le10': fp['sent_pct_short_le10'],
        'sent_pct_long_ge30': fp['sent_pct_long_ge30'],
        'hedges_per1k': fp['hedges_per1k'], 'assertives_per1k': fp['assertives_per1k'],
        'first_person_per1k': fp['first_person_per1k'],
        'pct_words_3plus_syll': fp['pct_words_3plus_syll'],
    }
    for f in feats:
        if f.startswith('fw:'):
            vec[f] = fp['function_words_per1k'].get(f[3:], 0.0)
        else:
            vec[f] = base[f]
    return vec

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('draft')
    ap.add_argument('--fingerprint', default=os.path.join(
        os.path.dirname(os.path.abspath(__file__)), '..', 'references', 'fingerprint.json'))
    a = ap.parse_args()
    ref_doc = json.load(open(a.fingerprint))
    feats, ref, bands = ref_doc['features'], ref_doc['reference'], ref_doc['bands']
    fp = fingerprint(open(a.draft, encoding='utf-8').read())
    if fp.get('words', 0) < 200:
        print(f"VERDICT: UNRELIABLE — draft has {fp.get('words',0)} words (<200); stylometry needs more text.")
        return
    vec = feature_vector(fp, feats)
    zs = sorted(((abs(vec[f] - ref[f]['mean']) / ref[f]['sd'], f, vec[f], ref[f]['mean']) for f in feats), reverse=True)
    delta = sum(z for z, *_ in zs) / len(zs)
    verdict = 'CLOSE' if delta <= bands['close_max'] else ('DRIFTING' if delta <= bands['drifting_max'] else 'OFF-VOICE')
    print(f"Draft: {a.draft} ({fp['words']} words)")
    print(f"Delta vs Porter corpus fingerprint: {delta:.3f}  (bands: CLOSE <= {bands['close_max']}, DRIFTING <= {bands['drifting_max']})")
    print(f"VERDICT: {verdict}")
    print("Top contributing features (draft vs corpus mean):")
    for z, f, dv, mv in zs[:5]:
        print(f"  {f}: {dv} vs {mv} (z={z:.2f})")

if __name__ == '__main__':
    main()
