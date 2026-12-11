/*
 * wordfreq.c - zaehlt Woerter aus stdin und gibt die haeufigsten aus.
 * Testprogramm fuer C-nach-Rust-Uebersetzungsversuche.
 *
 * Aufruf:  ./wordfreq [-n N] [-x] < eingabe.txt
 *   -n N  nur die N haeufigsten Woerter ausgeben (Standard 10, 0 = alle)
 *   -x    zusaetzlich den 32-Bit-FNV-1a-Hash jedes Worts ausgeben
 *
 * Ein Wort ist eine Folge von ASCII-Buchstaben und -Ziffern. Alle anderen
 * Bytes (auch UTF-8-Umlaute) trennen Woerter. Woerter werden klein
 * geschrieben und nach MAX_WORD Zeichen abgeschnitten.
 *
 * Bewusst enthaltene Stolperstellen fuer die Uebersetzung:
 *   1. Hashtabelle mit verketteten Listen aus malloc/free (Ownership)
 *   2. Rehashing durch Umhaengen bestehender Knoten (Aliasing, Zeiger auf Zeiger)
 *   3. Zeigerarithmetik und In-place-Aenderung des Eingabepuffers
 *   4. uint32_t-Ueberlauf im Hash: in C definiert, in Rust (Debug) eine Panic
 *   5. qsort mit void*-Vergleichsfunktion (Funktionszeiger, Casts)
 *   6. veraenderbarer globaler Zustand (static)
 *   7. strtol-Semantik beim Argument -n (Leerzeichen, "+", leerer String)
 *   8. interne Tabellengroesse ist Teil der Ausgabe ("buckets")
 *
 * Das Programm ist frei von undefiniertem Verhalten, und die Ausgabe ist
 * deterministisch (Gleichstand wird alphabetisch aufgeloest).
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define INITIAL_BUCKETS 16 /* muss eine Zweierpotenz sein */
#define MAX_LOAD_NUM 3     /* Rehash ab Fuellgrad 3/4 */
#define MAX_LOAD_DEN 4
#define MAX_WORD 64

typedef struct entry {
    char *word;
    unsigned long count;
    uint32_t hash;
    struct entry *next;
} entry;

typedef struct {
    entry **buckets;
    size_t nbuckets;
    size_t size;
} table;

static unsigned long total_words = 0;
static unsigned long truncated_words = 0;

static uint32_t fnv1a(const char *s) {
    uint32_t h = 2166136261u;
    while (*s) {
        h ^= (unsigned char)*s++;
        h *= 16777619u; /* Ueberlauf ist gewollt */
    }
    return h;
}

static char *dup_string(const char *s, size_t len) {
    char *copy = malloc(len + 1);
    if (!copy)
        return NULL;
    memcpy(copy, s, len);
    copy[len] = '\0';
    return copy;
}

static int table_init(table *t, size_t nbuckets) {
    t->buckets = calloc(nbuckets, sizeof *t->buckets);
    if (!t->buckets)
        return -1;
    t->nbuckets = nbuckets;
    t->size = 0;
    return 0;
}

static int table_grow(table *t) {
    size_t newn = t->nbuckets * 2;
    entry **nb = calloc(newn, sizeof *nb);
    if (!nb)
        return -1;
    for (size_t i = 0; i < t->nbuckets; i++) {
        entry *e = t->buckets[i];
        while (e) {
            entry *next = e->next; /* Knoten umhaengen, nicht kopieren */
            size_t j = e->hash & (newn - 1);
            e->next = nb[j];
            nb[j] = e;
            e = next;
        }
    }
    free(t->buckets);
    t->buckets = nb;
    t->nbuckets = newn;
    return 0;
}

/* Zaehlt ein Wort; legt den Eintrag bei Bedarf an. -1 bei Speichermangel. */
static int table_add(table *t, const char *word, size_t len) {
    char buf[MAX_WORD + 1];
    memcpy(buf, word, len);
    buf[len] = '\0';
    uint32_t h = fnv1a(buf);
    entry **slot = &t->buckets[h & (t->nbuckets - 1)];
    for (entry *e = *slot; e; e = e->next) {
        if (e->hash == h && strcmp(e->word, buf) == 0) {
            e->count++;
            return 0;
        }
    }
    entry *e = malloc(sizeof *e);
    if (!e)
        return -1;
    e->word = dup_string(buf, len);
    if (!e->word) {
        free(e);
        return -1;
    }
    e->count = 1;
    e->hash = h;
    e->next = *slot;
    *slot = e;
    t->size++;
    if (t->size * MAX_LOAD_DEN > t->nbuckets * MAX_LOAD_NUM)
        return table_grow(t);
    return 0;
}

static void table_free(table *t) {
    for (size_t i = 0; i < t->nbuckets; i++) {
        entry *e = t->buckets[i];
        while (e) {
            entry *next = e->next;
            free(e->word);
            free(e);
            e = next;
        }
    }
    free(t->buckets);
    t->buckets = NULL;
    t->nbuckets = 0;
    t->size = 0;
}

/* Liest stdin komplett in einen wachsenden Puffer (nicht nullterminiert). */
static char *read_all(FILE *in, size_t *out_len) {
    size_t cap = 4096, len = 0, n;
    char *buf = malloc(cap);
    if (!buf)
        return NULL;
    while ((n = fread(buf + len, 1, cap - len, in)) > 0) {
        len += n;
        if (len == cap) {
            char *bigger = realloc(buf, cap * 2);
            if (!bigger) {
                free(buf);
                return NULL;
            }
            buf = bigger;
            cap *= 2;
        }
    }
    *out_len = len;
    return buf;
}

static int is_word_byte(unsigned char c) {
    return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
           (c >= '0' && c <= '9');
}

/* Zerlegt den Puffer in Woerter; schreibt Grossbuchstaben in place klein. */
static int count_words(table *t, char *buf, size_t len) {
    char *p = buf, *end = buf + len;
    while (p < end) {
        while (p < end && !is_word_byte((unsigned char)*p))
            p++;
        char *start = p;
        while (p < end && is_word_byte((unsigned char)*p)) {
            if (*p >= 'A' && *p <= 'Z')
                *p = (char)(*p - 'A' + 'a');
            p++;
        }
        size_t wlen = (size_t)(p - start);
        if (wlen == 0)
            continue;
        if (wlen > MAX_WORD) {
            wlen = MAX_WORD;
            truncated_words++;
        }
        if (table_add(t, start, wlen) != 0)
            return -1;
        total_words++;
    }
    return 0;
}

static int cmp_entries(const void *a, const void *b) {
    const entry *x = *(const entry *const *)a;
    const entry *y = *(const entry *const *)b;
    if (x->count != y->count)
        return x->count < y->count ? 1 : -1;
    return strcmp(x->word, y->word);
}

static entry **table_to_sorted_array(const table *t) {
    entry **arr = malloc((t->size ? t->size : 1) * sizeof *arr);
    if (!arr)
        return NULL;
    size_t k = 0;
    for (size_t i = 0; i < t->nbuckets; i++)
        for (entry *e = t->buckets[i]; e; e = e->next)
            arr[k++] = e;
    qsort(arr, t->size, sizeof *arr, cmp_entries);
    return arr;
}

static int parse_args(int argc, char **argv, long *top, int *show_hash) {
    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "-x") == 0) {
            *show_hash = 1;
        } else if (strcmp(argv[i], "-n") == 0 && i + 1 < argc) {
            char *endp;
            long v = strtol(argv[++i], &endp, 10);
            if (*endp != '\0' || v < 0)
                return -1;
            *top = v;
        } else {
            return -1;
        }
    }
    return 0;
}

int main(int argc, char **argv) {
    long top = 10;
    int show_hash = 0;
    if (parse_args(argc, argv, &top, &show_hash) != 0) {
        fprintf(stderr, "usage: wordfreq [-n N] [-x] < input\n");
        return 2;
    }

    size_t len = 0;
    char *buf = read_all(stdin, &len);
    table t = {NULL, 0, 0};
    if (!buf || table_init(&t, INITIAL_BUCKETS) != 0 ||
        count_words(&t, buf, len) != 0) {
        fprintf(stderr, "out of memory\n");
        free(buf);
        table_free(&t);
        return 1;
    }
    free(buf); /* Woerter wurden kopiert, der Puffer wird nicht mehr gebraucht */

    entry **arr = table_to_sorted_array(&t);
    if (!arr) {
        fprintf(stderr, "out of memory\n");
        table_free(&t);
        return 1;
    }

    size_t limit = t.size;
    if (top > 0 && (unsigned long)top < t.size)
        limit = (size_t)top;

    printf("words: %lu, unique: %zu, truncated: %lu, buckets: %zu\n",
           total_words, t.size, truncated_words, t.nbuckets);
    for (size_t i = 0; i < limit; i++) {
        if (show_hash)
            printf("%7lu  %08x  %s\n", arr[i]->count,
                   (unsigned int)arr[i]->hash, arr[i]->word);
        else
            printf("%7lu  %s\n", arr[i]->count, arr[i]->word);
    }

    free(arr);
    table_free(&t);
    return 0;
}
