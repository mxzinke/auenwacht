"""Search Wikimedia Commons for openly licensed recordings through its public API.

python3 -I spiel/klangwerk/commons.py "blacksmith anvil" "church bell ringing" ...
Prints licence, length, size, author and title. Only CC0, public domain and CC BY are listed.
"""
import json, re, sys, time, urllib.error, urllib.parse, urllib.request

API = 'https://commons.wikimedia.org/w/api.php?'
AGENT = {'User-Agent': 'open-game-sound-search/1.0 (python-urllib)'}
FREE = re.compile(r'^(cc0|cc[- ]by[- ][1-4]|public domain|pd)', re.I)


def ask(**query):
    query.update(format='json', action='query')
    for wait in (15, 40, 90, 0):
        try:
            with urllib.request.urlopen(urllib.request.Request(API + urllib.parse.urlencode(query), headers=AGENT), timeout=30) as r:
                return json.load(r)
        except urllib.error.HTTPError as error:
            if error.code != 429 or not wait:
                raise
            time.sleep(max(wait, int(error.headers.get('Retry-After') or 0)))


def plain(html):
    return re.sub(r'\s+', ' ', re.sub(r'<[^>]+>', '', html or '')).strip()


def search(words, limit=40):
    found = ask(generator='search', gsrsearch=words + ' filetype:audio', gsrnamespace=6, gsrlimit=limit,
                prop='imageinfo', iiprop='url|size|extmetadata')
    for page in found.get('query', {}).get('pages', {}).values():
        info = page['imageinfo'][0]
        meta = {k: plain(str(v.get('value'))) for k, v in info.get('extmetadata', {}).items()}
        yield dict(title=page['title'], url=info['url'], page=info['descriptionurl'], seconds=info.get('duration', 0),
                   mb=info['size'] / 1e6, licence=meta.get('LicenseShortName', '?'), author=meta.get('Artist', '?')[:60],
                   about=meta.get('ImageDescription', '')[:110])


if __name__ == '__main__':
    for words in sys.argv[1:]:
        print('##', words, flush=True)
        for hit in search(words):
            if FREE.match(hit['licence']) and hit['seconds'] < 900:
                print(f"{hit['licence']:14.14} {hit['seconds']:6.1f}s {hit['mb']:5.1f}MB {hit['author'][:24]:24} | {hit['title'][5:]} | {hit['about']}")
        time.sleep(5)
