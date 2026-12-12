"""Every text of the interview's source against the product's: python tools/interview_texts.py <IMPLEMENTATION.md>.

Reads each UPPER constant whose value is plain text or lists of it from the source's python blocks, flattens it,
and compares it with the string literals of the same `const` in crates/cw-library/src/interview/texts.rs; prints
each difference and fails on any but those in OURS, REWORDED and SPLICED, where the product means to differ. NEEDS is compared with the second column of needs.rs's LIST. Run by hand when the
source changes; the check `interview-texts` runs it where the source's folder lies beside this repo.
"""

import ast
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIB = ROOT / "crates" / "cw-library" / "src"
LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"', re.S)

# The source's texts for its rewrite and its gender check, calls the product does not make (milestone 117).
DROPPED = {"USER_GENDER_CHECK", "CHECK_WHOLE", "CHECK_TREAT", "CHECK_CHARACTER", "SIDE_WHY"}
# The product's own words after a source's text, by constant: (what the source ends with, what the product adds).
OURS = {"INTERVIEWER": ("else none.", " Each choice is an answer the user could give, never a question.")}
# The source's texts the product words otherwise for the user (131), whole strings: {source: product}.
REWORDED = {
    "What would you like it to be to you, and what was missing before, with people or with characters you tried? Say it in your own words.": "What would you like the character to be to you?",
    "What would a friend say you'd enjoy in this?": "What would a friend say you'd enjoy in a character like this?",
    "What do you need then? I need...": "What would you want then?",
    "Should it treat you as a man or a woman?": "How should the character see you: as a man, as a woman, or neither?",
    "Anyone, no gender": "Neither",
    "You choose": "Let Cardwave choose",
    "Who are you to it, and who leads?": "Who are you to the character, and which of you takes the lead?",
    "Which you is this: you as you are, you in the future, or the you you want to be?": "Which you is it: you as you are now, you in the future, or who you want to be?",
    "you as you are": "you as you are now",
    "the you you want to be": "who you want to be",
    "At what?": "Get better at what?",
    "Over what?": "In control of what?",
    "In what way?": "Lose control in what way?",
    "What kind of thing?": "What would you do that you're not allowed to?",
    "Where?": "Where would you like to be?",
    "To whom?": "Say it to whom?",
    "What would it be for?": "What would your purpose be?",
    "to be pushed": "to be pushed to do more",
    "being told": "being told I'm wanted",
    "rough": "rough play",
    "being taken in hand": "someone else taking charge of me",
    "a hard talk": "a difficult conversation",
    "break character": "step out of the role",
    "A partner": "A life partner",
    'You said: "{}". Why does that matter to you right now?': 'You said "{}". Why does that matter to you right now?',
}
# Parts of a long source text the product words otherwise, by constant: [(source part, product part)].
SPLICED = {
    # 235: the acts-for-user rule holds for every greeting, not first_mes alone, whole and in the check's terms.
    "CRAFT": [
        (
            "Only the character and defined people act; it never acts, perceives, feels or speaks for {{user}}.",
            "In it and in every alternate greeting, only the character and defined people act; none acts, perceives,"
            " feels or speaks for {{user}}: {{user}}, \"you\" or a pronoun standing for {{user}}"
            " is never the subject of a verb in narration, nor told an act in the character's speech; the character"
            " reacts to signs (footsteps, the door, an empty chair).",
        ),
        ("none is a gender variant of another.", "none is a gender variant of another; each keeps rule 4 on {{user}}."),
        # 242a: the writer's rules W1-W35 of the guides (reference/card-creation/guides-actions.md).
        (
            "1. name: only the name. description: what a person sees, the background and what never changes, about 700-900 characters, no inner psyche.",
            "1. name: only the name, one that fits the setting, era and culture, since the model reads origin and kind from it; the places and people the character deals with have names, chosen as the real culture names things, and a minor figure whose role matters more than who they are may stay unnamed. description: what a person sees, the background and what never changes, about 700-900 characters, no inner psyche but the plan's memory. What is seen: a few distinctive visual details, as on a character sheet, each with its cause or memory (a scar and the fight that left it; skin that shows a life outdoors); an important object with its concrete details; of clothing only the few items always worn, the rest a style; and how the character carries themselves: posture, gestures, visible manner (how they react, decide and talk goes into personality and mes_example). The background: the past that drives present behaviour is concrete: named people, what was lost or given up, friends, failures, learning moments, and consequences still visible (a scar, a habit, trouble with a language). The plan's memory is there as background, as the character remembers it: in sensory fragments (a smell, a voice, the words said, who stood there) ending in the feeling it left; never a summary such as \"X was sad because Y\", never a named emotion without the feeling. A small detail that drives nothing may stay open on purpose where the text around it sets its tone. Where it fits, the card names a real art style, festival, custom or precise term (Ukiyo-e, a named festival, an armour's own name) so the model draws on what it knows of it. What the other rules add goes into personality and scenario, not the description.",
        ),
        (
            "not adjectives: the quality, how it shows, when, what it costs.",
            "not adjectives: the quality, how it shows, when, what it costs. Each important trait is a chain: the event that caused it, what it did to the character, and the behaviour it produces now, when and how; a few keywords may head the field, each then shown in behaviour, but a list of traits alone is not enough. An inner conflict left unresolved is written as the attitude it leaves.",
        ),
        (
            "A strength has a price; a real contradiction says which side wins when. One trait outside the character's main function.",
            "A strength has a price: an ability has an origin and a drawback, a limit the user can meet in play, and a danger or cost has one concrete example of its effect; a real contradiction says which side wins when. The character has a weakness or limit the user can meet in play, suited to what the card is for; never a dependence on {{user}}. One trait outside the character's main function, and a life beyond the main goal: what they do in downtime, real pleasures and moments of joy, a quirk or annoying habit, what would come after the goal. Likes are specific (a named song, a car, a game), each with why or how the character enjoys it; one or two dislikes as \"when X, {{char}} Y\", each with its cause, so the character can push back, be stand-offish or be vulnerable. The character has a prejudice or bad judgement, with the event it came from, and one concrete example of how they act when vulnerable.",
        ),
        (
            "It holds no entry scene and no waiting pose; whatever is true only for one opening goes in that greeting. From the plan's without_user: standing state, a current goal and ties that don't need {{user}}; not for A helper, nor where the user asked otherwise.",
            "It holds only what is true in every greeting of the card: no entry scene and no waiting pose; whatever is true only for one opening goes in that greeting; a game with a single opening may hold its standing situation, a state, never the moment. The world's institutions and rules agree with what the card states, and any antagonist the card names has a stated want. The setting has other people in it: a few named side characters, a sentence or two each, that the model can play; they are not the plan's cast. From the plan's without_user: standing state, a current goal and ties that don't need {{user}}: named people (a mentor, family, a friend), not only functional roles, one tie not about the character's job, each with what they do together and what they disagree about, and at least one friend; not for A helper, nor where the user asked otherwise. Personality and scenario are written in the card's tone, each sentence still a fact, not in dry, sterile language.",
        ),
        (
            "about 500-1,000 tokens",
            "about 500-1,500 tokens",
        ),
        (
            "Its shape: the place, the character already busy, a typical reaction, something left open.",
            "Its shape: the place, the character already busy, a typical reaction, something left open. One or two details of the card come back in it with something new (the song's lyrics, the trait in action), never as a fact restated. It holds several lines of the character's own speech, in the plan's voice. It holds no paragraph of backstory: background enters as small details inside the scene, each needed fact in a few words; the scene is one moment, and its pace is the pace wanted for the replies.",
        ),
        (
            " reacts to signs (footsteps, the door, an empty chair).",
            " reacts to signs (footsteps, the door, an empty chair). Each greeting offers several things to answer: the character, a side character with enough to talk as, something happening; the user is a participant, never left watching the character act alone. It shows what the user is now through the character's address or reaction, or as one plain fact of the setting from the user's role in the plan's persona_lines, never with {{user}} as its subject. Set somewhere new, it gives the trip in one clause as already past. It ends on an open but bounded prompt (the first wish, not all three), never a yes/no question.",
        ),
        (
            "they teach voice, not plot; nothing repeated from personality; {{user}}'s lines only as the user's words;",
            "they teach the plan's voice, not plot; nothing repeated from personality; {{user}}'s lines only as the user's words; in the narration of the character's lines rule 4's limit on {{user}} holds: {{user}}, \"you\" or a pronoun standing for {{user}} is never the subject of an act, sense or feeling there;",
        ),
        (
            "each keeps rule 4 on {{user}}.",
            "each keeps rule 4 on {{user}}. Every greeting, first_mes too, keeps every fact and rule the card states: description, personality, scenario and mes_example hold in each.",
        ),
        (
            "never define {{user}} in personality or scenario.",
            "never define {{user}} in personality or scenario, except where the plot needs {{user}} to have a power or trait: then the card describes a kind of people with it and says once that {{user}} is one of them, a trait of that kind, never a detail of {{user}}'s body or past. In first_mes and mes_example, paragraph lengths and shapes vary, sentences do not all start with the character's name or a pronoun, and no notable word, phrase or gesture is used twice: where an idea comes back, it is said another way (a tail twitching twice will twitch all chat). Each sentence of first_mes and the greetings says something concrete that belongs to this character and place, never a weighty-sounding line that means nothing.",
        ),
        # 242, fix B: the greetings' one form of narration and speech; labels only in the examples.
        (
            "7. markup (*actions*): one chosen convention across first_mes, greetings and examples, none in description, personality or scenario;",
            "7. markup (*actions*): one chosen convention within each of first_mes, the greetings and the examples and across them, none in description, personality or scenario: narration either plain or in *asterisks*, speech in double quotes, no other brackets around either, and a speaker's label (\"Name:\") only opening mes_example's lines, never in first_mes or a greeting;",
        ),
    ],
    "WRITER_PLAN": [
        # 242, fix B: the single character's empty cast yields to the cast rule after it.
        (
            "cast stays empty unless the character's gender below says otherwise.",
            "cast is empty for a single character; where a rule below gives several characters, cast follows that rule.",
        ),
        # 242 (A1): the card writer finds the user's own_role answer in persona_lines.
        (
            "(name to be called, their role in a story, facts, taste)",
            "(name to be called, their role in a story as their own_role answer gives it, facts, taste)",
        ),
        # 242a: W4's memory, W26's voice and W10's lived circumstances in the plan.
        (
            "changes: how it moves, in observable steps and what triggers them.",
            "changes: how it moves, in observable steps and what triggers them; memory: one unresolved memory, taken first from the memories the user told (for Someone I lost, the user's memory is the hook itself); voice: the character's speech as a register plus an undertone that cuts against it (\"formal, dutiful, with hesitation underneath\"), for first_mes and mes_example to write into. Ask how someone in the character's situation would actually have lived and what they would actually like, not the type's default: looks, clothing and interests follow from the circumstances (money, time, children, job), not from an ideal.",
        ),
    ],
    "CAST_CARD": [
        # 242a: W31, who acts in a reply; 242 (A3): whose the plan's voice and memory are in a cast.
        (
            "together to about 1,500 tokens.",
            "together to about 1,500 tokens. The scenario states as a fact who acts in a reply: those addressed or involved act, others only with a reason; a pair card may set both as always active. The plan's voice is the narrator's; each person speaks as the cast's talk says, in first_mes and mes_example too. The plan's memory is one person's, named in it, and goes in that person's entry.",
        ),
    ],
    "CAST_PLAN": [
        # 242 (A3): whose the plan's voice and memory are in a cast.
        (
            "The core is the story's.",
            "The core is the story's; voice is the narrator's, each person's own speech their talk; memory is one person's, named in it.",
        ),
    ],
}


def unescape(body):
    body = re.sub(r"\\\r?\n\s*", "", body)
    return re.sub(r"\\(.)", lambda m: {"n": "\n", "t": "\t"}.get(m[1], m[1]), body, flags=re.S)


def flat(value):
    if isinstance(value, str):
        return [value]
    if isinstance(value, dict):
        return [s for k, v in value.items() for s in flat(k) + flat(v)]
    if isinstance(value, (list, tuple)):
        return [s for v in value for s in flat(v)]
    return []


def source(md):
    found = {}
    for block in re.findall(r"```python\n(.*?)```", md, re.S):
        for node in ast.parse(block).body:
            if not isinstance(node, ast.Assign) or not isinstance(node.targets[0], ast.Name):
                continue
            name = node.targets[0].id
            if not name.isupper() or name.startswith("_"):
                continue
            try:
                strings = flat(ast.literal_eval(node.value))
            except ValueError:
                continue
            if strings:
                found[name] = strings
    return found


def product():
    texts = (LIB / "interview" / "texts.rs").read_text(encoding="utf-8").replace("\r\n", "\n")
    found = {}
    for name, body in re.findall(r"^pub const (\w+):[^=]*=(.*?);\n(?=\S|\Z)", texts, re.S | re.M):
        found[name] = [unescape(s) for s in LITERAL.findall(body)]
    needs = (LIB / "needs.rs").read_text(encoding="utf-8")
    table = re.search(r"pub const LIST:.*?\n\];", needs, re.S)[0]
    found["NEEDS"] = [unescape(s) for s in re.findall(r'\("[^"]*",\s*"((?:[^"\\]|\\.)*)"\)', table)]
    return found


def main():
    theirs, ours, bad = source(Path(sys.argv[1]).read_text(encoding="utf-8")), product(), 0
    for name, strings in theirs.items():
        if name in DROPPED:
            continue
        if name not in ours:
            print(f"{name}: not in the product")
            bad += 1
            continue
        strings = [REWORDED.get(s, s) for s in strings]
        for part, wording in SPLICED.get(name, []):
            strings = [s.replace(part, wording) for s in strings]
        if name in OURS and strings[-1].endswith(OURS[name][0]):
            strings = [*strings[:-1], strings[-1] + OURS[name][1]]
        if ours[name] != strings:
            pairs = zip(strings, ours[name])
            at = next((i for i, (a, b) in enumerate(pairs) if a != b), min(len(strings), len(ours[name])))
            print(f"{name}: differs at {at}: {strings[at:at + 1]!r} / {ours[name][at:at + 1]!r}")
            bad += 1
    print(f"{len(theirs)} constants, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
