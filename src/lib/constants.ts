export const GENRES = [
  "Alternative", "Ambient", "Blues", "Classical", "Country", "Dance", "Electronic",
  "Experimental", "Folk", "Funk", "Gospel", "Hip Hop", "Indie", "Instrumental", "Jazz", "Latin",
  "Metal", "Pop", "Punk", "R&B", "Reggae", "Rock", "Ska", "Soul", "Soundtrack", "Vocal", "World",
];

export const EQ_BANDS = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];

export const EQ_PRESETS: Record<string, number[]> = {
  Flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  "Bass boost": [6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
  "Treble boost": [0, 0, 0, 0, 0, 2, 4, 5, 6, 6],
  "Vocal boost": [-5, -4, -2, 3, 5, 6, 5, 3, 1, 0],
  "Vocal cut": [4, 3, 2, -2, -4, -5, -4, 2, 3, 4],
  Rock: [4, 3, 2, 0, -1, 0, 2, 3, 4, 4],
  Pop: [-1, 0, 2, 3, 3, 2, 0, -1, -1, -1],
  Classical: [3, 2, 1, 0, -1, 0, 1, 2, 3, 3],
  Jazz: [2, 1, 0, 1, 2, 1, 0, 1, 2, 2],
  "Hip hop": [5, 4, 2, 1, 0, -1, -1, 0, 2, 3],
  Electronic: [4, 3, 2, 0, -2, 0, 2, 3, 4, 4],
};

export const HOME_SECTIONS: Record<string, string> = {
  playlists: "Playlists",
  recent: "Recently played",
  added: "Recently added",
  top: "Most played",
  favorites: "Favorites",
};
