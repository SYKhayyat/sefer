p = '~/.cache/ksav-crew/w-scan/ksav/lex/src/lib.rs'
s = open(p).read()
old = '''/// Names are shared: a sefer has dozens of command names and tens of thousands
/// of frames, so each distinct name is allocated once per pass and cloned as an
/// `Arc` (#443).
struct NamePool<'a> {
    names: HashMap<&'a str, Arc<str>>,
}

impl<'a> NamePool<'a> {
    fn new() -> Self {
        NamePool {
            names: HashMap::new(),
        }
    }

    fn intern(&mut self, name: &'a str) -> Arc<str> {
        if let Some(held) = self.names.get(name) {
            return Arc::clone(held);
        }
        let shared: Arc<str> = Arc::from(name);
        self.names.insert(name, Arc::clone(&shared));
        shared
    }
}'''
new = '''/// Names are shared: a sefer has dozens of command names and tens of thousands
/// of frames, so each distinct name is allocated once per pass and cloned as an
/// `Arc` (#443). Most documents use only a handful of names, so a small linear
/// list serves them without a hash table allocation; past that it switches to
/// a map so a document with hundreds of distinct names stays linear overall.
struct NamePool<'a> {
    small: Vec<(&'a str, Arc<str>)>,
    large: Option<HashMap<&'a str, Arc<str>>>,
}

impl<'a> NamePool<'a> {
    fn new() -> Self {
        NamePool {
            small: Vec::new(),
            large: None,
        }
    }

    fn intern(&mut self, name: &'a str) -> Arc<str> {
        if let Some(map) = &self.large {
            if let Some(held) = map.get(name) {
                return Arc::clone(held);
            }
        } else {
            for (held, shared) in &self.small {
                if *held == name {
                    return Arc::clone(shared);
                }
            }
        }
        let shared: Arc<str> = Arc::from(name);
        match &mut self.large {
            Some(map) => {
                map.insert(name, Arc::clone(&shared));
            }
            None => {
                self.small.push((name, Arc::clone(&shared)));
                if self.small.len() > 32 {
                    let mut map = HashMap::with_capacity(64);
                    for (held, at) in self.small.drain(..) {
                        map.insert(held, at);
                    }
                    self.large = Some(map);
                }
            }
        }
        shared
    }
}'''
assert old in s
s = s.replace(old, new)
open(p, 'w').write(s)

# ---- lexwasm: Names hybrid + encode_into reusing RESULT ----
p = '~/.cache/ksav-crew/w-scan/ksav/lexwasm/src/lib.rs'
s = open(p).read()
old = '''struct Names<'a> {
    map: HashMap<&'a str, u32>,
    offsets: Vec<u32>,
    blob: Vec<u8>,
}

impl<'a> Names<'a> {
    fn new() -> Self {
        Names {
            map: HashMap::new(),
            offsets: Vec::new(),
            blob: Vec::new(),
        }
    }

    fn index(&mut self, name: &'a str) -> u32 {
        if let Some(&index) = self.map.get(name) {
            return index;
        }
        let index = self.offsets.len() as u32;
        self.map.insert(name, index);
        self.offsets.push(self.blob.len() as u32);
        self.blob.extend_from_slice(name.as_bytes());
        index
    }'''
new = '''struct Names<'a> {
    small: Vec<(&'a str, u32)>,
    large: Option<HashMap<&'a str, u32>>,
    offsets: Vec<u32>,
    blob: Vec<u8>,
}

impl<'a> Names<'a> {
    fn new() -> Self {
        Names {
            small: Vec::new(),
            large: None,
            offsets: Vec::new(),
            blob: Vec::new(),
        }
    }

    fn index(&mut self, name: &'a str) -> u32 {
        if let Some(map) = &self.large {
            if let Some(&index) = map.get(name) {
                return index;
            }
        } else {
            for &(held, index) in &self.small {
                if held == name {
                    return index;
                }
            }
        }
        let index = self.offsets.len() as u32;
        self.offsets.push(self.blob.len() as u32);
        self.blob.extend_from_slice(name.as_bytes());
        match &mut self.large {
            Some(map) => {
                map.insert(name, index);
            }
            None => {
                self.small.push((name, index));
                if self.small.len() > 32 {
                    let mut map = HashMap::with_capacity(64);
                    for (held, at) in self.small.drain(..) {
                        map.insert(held, at);
                    }
                    self.large = Some(map);
                }
            }
        }
        index
    }'''
assert old in s
s = s.replace(old, new)

# encode takes an output buffer and fills it, so RESULT's capacity is reused
s = s.replace('''fn encode(text: &str) -> Vec<u32> {
    let parts = ksav_lex::scan_parts(text);
    let strict = &parts.strict;
    let recovery = parts.recovery();
    let text_length = parts.text_length;

    let mut words: Vec<u32> = vec![0; HEADER_WORDS];
    words[TEXT_LENGTH] = text_length as u32;''', '''fn encode(text: &str, words: &mut Vec<u32>) {
    let parts = ksav_lex::scan_parts(text);
    let strict = &parts.strict;
    let recovery = parts.recovery();
    let text_length = parts.text_length;

    words.clear();
    words.resize(HEADER_WORDS, 0);
    words[TEXT_LENGTH] = text_length as u32;''')
# inside encode, references to &words / &mut words in helpers need adjusting: word_offset(&words) -> word_offset(words)
s = s.replace("word_offset(&words)", "word_offset(words)")
s = s.replace("push_ranges(&mut words,", "push_ranges(words,")
s = s.replace("    words.extend_from_slice(&name_offsets);", "    words.extend_from_slice(&name_offsets);")
s = s.replace("    words\n}\n\n/// Reserve room", "}\n\n/// Reserve room")
s = s.replace('''    let answer = encode(text);
    let out = result();
    *out = answer;
    match i32::try_from(out.len().saturating_mul(4)) {''', '''    let out = result();
    encode(text, out);
    match i32::try_from(out.len().saturating_mul(4)) {''')
open(p, 'w').write(s)
print("rust ok")
