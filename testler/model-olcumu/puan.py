# -*- coding: utf-8 -*-
"""olcum.json'daki yanıtları sayar, puan.json'a yazar ve tabloyu basar.

    python testler/model-olcumu/puan.py

Sayılan şeyler bilerek kabadır; metne verilen zararı ölçmez. Bir model hataları düzeltirken
cümleyi de yeniden yazabilir. O yüzden bu sayılar tek başına karar vermek için yetmez;
yanıtların okunması gerekir (bkz. README.md ve hakem.json).
"""
import difflib, io, json, os, re, sys

KOK = os.path.dirname(os.path.abspath(__file__))
sys.stdout.reconfigure(encoding='utf-8')
ornekler = json.load(io.open(os.path.join(KOK, 'ornekler.json'), encoding='utf-8'))
olcum = json.load(io.open(os.path.join(KOK, 'olcum.json'), encoding='utf-8'))


def temiz(s):
    s = re.sub(r'<think>.*?</think>', '', s or '', flags=re.S)
    s = re.sub(r'</?DÜZELT>', '', s)
    return s.strip()


ozet = {}
print('model | düzeltilen hata | beklenene benzerlik (en kötü) | aynen korunan hatasız metin | uzunluk oranı | token/sn | örnek başına sn')
for ad, kayit in olcum.items():
    duz = top = korunan = bos = 0
    ben = []
    oran = []
    for ornek, y in zip(ornekler, kayit['yanitlar']):
        t = temiz(y['yanit'])
        bos += not t
        for yanlis, dogru in ornek['hatalar']:
            top += 1
            if dogru == '':
                tamam = yanlis not in t
            else:
                # Doğrusu çıktıda olmalı; yanlışı kalmamalı (doğrunun ya da beklenen metnin
                # içinde zaten geçiyorsa bu ikinci koşul aranmaz).
                tamam = dogru in t and (
                    yanlis not in t or yanlis in dogru or yanlis in ornek['beklenen']
                )
            duz += tamam
        ben.append(difflib.SequenceMatcher(None, t, ornek['beklenen']).ratio())
        oran.append(len(t) / max(1, len(ornek['beklenen'])))
        if not ornek['hatalar'] and t == ornek['beklenen']:
            korunan += 1
    ys = kayit['yanitlar']
    z = ozet[ad] = {
        'duzeltilen': duz,
        'toplam': top,
        'benzerlik': round(sum(ben) / len(ben), 3),
        'enkotu': round(min(ben), 3),
        'temiz': korunan,
        'oran': round(sum(oran) / len(oran), 2),
        'bos': bos,
        'hiz': round(sum(a['hiz'] for a in ys) / len(ys), 1),
        'sn': round(sum(a['sn'] for a in ys) / len(ys)),
    }
    print(f"{ad} | {duz}/{top} | {z['benzerlik']} ({z['enkotu']}) | {korunan}/3 | {z['oran']} | {z['hiz']} | {z['sn']}")
json.dump(ozet, io.open(os.path.join(KOK, 'puan.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
