// Spanish: the grammar between words that a script can decide
// (common/voice.md, "Each language's grammar is checked"). The format is
// cs.mjs's; check-copy runs these on Spanish copy only (<html lang="es">,
// es.json, values-es/, es.lproj/, an `es: {` block).

import { pointerRule } from "./pointer.mjs";

const W = "(?<![\\p{L}\\p{N}])";
const GAP = "[\\s\\u00a0]+";
const as = (said, want) => (said[0] === said[0].toUpperCase() ? want[0].toUpperCase() + want.slice(1) : want);

export const rules = [
  {
    id: "al-del",
    what: "\"a el\" is \"al\", \"de el\" is \"del\"",
    fix: "Contract them: \"al parque\", \"del niño\". A name keeps its capital and its article: \"de El Salvador\".",
    find: new RegExp(`${W}([Aa]|[Dd]e)${GAP}el(?![\\p{L}])`, "gu"),
    check: (m) => `"${m[0]}" is "${as(m[1], m[1].toLowerCase() === "a" ? "al" : "del")}".`,
  },
  {
    id: "y-e",
    what: "\"y\" becomes \"e\" before an i sound",
    fix: "Write \"e\" before i- and hi-: \"padres e hijos\"; \"y\" stays before hie- and hia- (\"agua y hielo\").",
    find: new RegExp(`(?<![\\p{L}\\p{N}¿¡])([yY])${GAP}(h?[iíIÍ][\\p{L}]*)`, "gu"),
    check: (m) => (/^h[iíIÍ][aeouáéóú]/i.test(m[2]) ? "" : `"${m[0]}" is "${as(m[1], "e")} ${m[2]}".`),
  },
  {
    id: "o-u",
    what: "\"o\" becomes \"u\" before an o sound",
    fix: "Write \"u\" before o- and ho-: \"siete u ocho\", \"mujer u hombre\".",
    find: new RegExp(`${W}([oO])${GAP}(h?[oóOÓ][\\p{L}]*)`, "gu"),
    check: (m) => `"${m[0]}" is "${as(m[1], "u")} ${m[2]}".`,
  },
  pointerRule({
    id: "pointer-es",
    what: "a word that points (\"una de ellas\") has its noun in the same string",
    fix: "Name what it points at before it, in the same string (\"Elige hasta 3 metas. … una de ellas\"), or say the noun instead (\"una de tus metas\"). A noun only in the title or on the tiles doesn't count: the person reads this line on its own. Deliberate? Mark it: practices-allow copy: <the reason>.",
    example: "name the noun before it (\"Elige hasta 3 metas\") or write it instead (\"una de tus metas\").",
    words: {
      pointers: `(?:una|uno|alguna|alguno|ninguna|ninguno|cada${GAP}una|cada${GAP}uno|cualquiera|todas|todos|ambas|ambos|varias|varios|dos|tres|la${GAP}mayoría|muchas|muchos|pocas|pocos)${GAP}de${GAP}(?:ellas|ellos)`,
      numbers: "dos|tres|cuatro|cinco|seis|siete|ocho|nueve|diez|once|doce|varias|varios|muchas|muchos|algunas|algunos|pocas|pocos|ambas|ambos|todas|todos",
      determiners: "las|los|tus|sus|mis|nuestras|nuestros|vuestras|vuestros|estas|estos|esas|esos|aquellas|aquellos|unas|unos|otras|otros|demás",
      plural: "\\p{L}+s",
      // A string that starts with a plural noun: "Días", "Metas" (not "Puedes", "Además").
      starters: "\\p{Lu}\\p{L}*[aeiouáéó]s",
      notStarters: new Set(("más después además pues entonces antes mientras apenas tus sus las los es eres vas puedes tienes quieres " +
        "eliges abres cierras sabes ves necesitas estás haces das dices vuelves usas sigues nos les unas unos todas todos cuántas " +
        "cuántos tras jamás quizás atrás detrás lejos gracias otras otros estas estos esas esos").split(" ")),
      collective: "grupos?|conjuntos?|listas?|par|pares|familias?|equipos?|selección|categorías?",
      and: "y|e|o|u",
    },
  }),
];

// Buttons whose whole label names no outcome (check-ui outcome).
export const vagueButtons = ["ok", "aceptar", "cancelar", "sí", "no", "confirmar", "enviar", "rechazar", "proceder", "abortar"];

// A button that starts with one of these asks the person to fetch what the screen is for
// (common/it-just-works.md, "The app loads it by itself"); with one of the second list it is a retry after a failure.
export const loadButtons = ["cargar", "obtener datos", "mostrar datos"];
export const retryWords = ["de nuevo", "otra vez"];

// A flow's step as a board says it (a regex, the step first), and how a way back's name starts
// (ui/visual-craft.md, "A way back is a button you can see").
export const stepWords = ["paso (\\d+) de (\\d+)"];
export const backWords = ["volver", "atrás", "anterior", "paso anterior"];
