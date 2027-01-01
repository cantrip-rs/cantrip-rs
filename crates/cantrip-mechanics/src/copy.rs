//! Copy effects many cards print (CR 707).

use cantrip_api::*;

use crate::{effects, players};

/// What a permanent that may enter as a copy asks (CR 707.2): yes, and what it copies is chosen next. Spark Double asks it
/// through `enter_as_copy_of_one_of` too.
pub const COPY_AS_ENTERS: Question =
    Question::new("CopyAsEnters", "enter as a copy?", "You choose what it copies next. If you don't, it enters as itself", "Choose a copy", "Enter as itself");

/// "You may have this [permanent] enter as a copy of any [permanent that passes `eligible`] on the battlefield, except
/// [`exception`]" (CR 614.1c, 707.2, 707.9): a choice, not a target (CR 608.2d), so hexproof and protection narrow nothing
/// and an opponent's permanent is as available as your own. With nothing to copy nothing is asked, and with one candidate which to copy is not. The exception becomes part of the copy's own copiable values (CR 707.9b),
/// so a later copy of it has it too. Use it as `CardDef::enters_as_copy` (CR 616.1c). Phantasmal Image (a creature; an Illusion with a
/// sacrifice ability) and Phyrexian Metamorph (an artifact or a creature; an artifact too) print it.
pub fn enter_as_copy(
    g: &mut dyn Game,
    entry: &mut Entering,
    eligible: fn(&Chars) -> bool,
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
) -> Result<(), Suspend> {
    enter_as_copy_asking(g, entry, eligible, exception, &COPY_AS_ENTERS)
}

/// `enter_as_copy`, asked in the card's own words, for a card whose copy does something more as it enters that the question
/// must say. (Lands that "enter tapped as a copy" use `enter_tapped_as_copy_of_one_of`.)
pub fn enter_as_copy_asking(
    g: &mut dyn Game,
    entry: &mut Entering,
    eligible: fn(&Chars) -> bool,
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
    question: &'static Question,
) -> Result<(), Suspend> {
    let candidates = others_on_the_battlefield(g, entry, eligible);
    enter_as_copy_of_one_of(g, entry, &candidates, exception, question)
}

/// The permanents "any [permanent that passes `eligible`] on the battlefield" offers the one entering (CR 614.12, 707.2): whoever
/// controls them, by the characteristics they have now, and never the one entering. The candidates of `enter_as_copy_asking`; Altered
/// Ego, Flesh Duplicate, Jwari Shapeshifter, Masterwork of Ingenuity, Undercover Operative and Wall of Stolen Identity take them for
/// `enter_as_copy_and` and `enter_as_copy_judging`.
pub fn others_on_the_battlefield(g: &dyn Game, entry: &Entering, eligible: impl Fn(&Chars) -> bool) -> Vec<ObjectId> {
    g.state().battlefield().iter().copied().filter(|&id| id != entry.object && eligible(&g.chars(id))).collect()
}

/// "You may have this [permanent] enter as a copy of a creature an opponent controls, except [`exception`]" (CR 614.1c, 707.2,
/// 707.9): a choice, not a target (CR 608.2d). The opponents are those of the player it enters under (CR 110.2, 614.12, 102.3). With no
/// such creature nothing is asked. Imposter Mech, Malleable Impostor and Mocking Doppelganger print it.
pub fn enter_as_copy_of_creature_an_opponent_controls(
    g: &mut dyn Game,
    entry: &mut Entering,
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
) -> Result<(), Suspend> {
    let you = entry.controller;
    let mut candidates = others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature));
    candidates.retain(|&id| g.state().opponents(you).any(|p| p == g.controller(id)));
    enter_as_copy_of_one_of(g, entry, &candidates, exception, &COPY_AS_ENTERS)
}

/// `enter_as_copy_asking` over the permanents the caller has already chosen: for a card whose "any creature on the
/// battlefield" is narrowed by something the entering permanent knows (Mockingbird's mana value no greater than the mana
/// spent to cast it), which a `fn(&Chars)` filter cannot see. `candidates` must not hold the entering permanent. It is the body of
/// `enter_as_copy_asking`, so every `enter_as_copy` card goes through it (Clone, Evil Twin, Phantasmal Image, Phyrexian Metamorph,
/// Omni-Changeling); Mockingbird and Voq call it directly.
pub fn enter_as_copy_of_one_of(
    g: &mut dyn Game,
    entry: &mut Entering,
    candidates: &[ObjectId],
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
    question: &'static Question,
) -> Result<(), Suspend> {
    enter_as_copy_and(g, entry, candidates, exception, CopyAlso::NONE, question).map(|_| ())
}

/// The body of every "you may have this enter as a copy of ..." here: `enter_as_copy_of_one_of`, with what the copy effect does
/// besides giving copiable values (`also`, CR 707.9e, 707.9g: Spark Double's additional counters, Superior Spider-Man's "When
/// you do"), which the engine does once no other copy effect is applied after it. The answer is what it enters as a copy of by this
/// effect, None where this effect made no copy - declined, or nothing to copy - whatever an earlier one made of it (a Clone
/// copying this card, CR 707.9a). A card whose effect says more in a sentence of its own ("enter tapped as a copy"; Dominion
/// Saboteur's "If you do, it enters with ...") does it on that answer, never on `Entering::copy`, which is an earlier copy
/// effect's as well.
pub fn enter_as_copy_and(
    g: &mut dyn Game,
    entry: &mut Entering,
    candidates: &[ObjectId],
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
    also: CopyAlso,
    question: &'static Question,
) -> Result<Option<ObjectId>, Suspend> {
    enter_as_copy_judging(g, entry, candidates, |g, _, _, values| (exception(g, values), also), question)
}

/// `enter_as_copy_and` for an exception that turns on what is copied or on what the copy would be: `judge` is given the entry before
/// this copy effect, the object chosen and its copiable values, and answers the values with the exceptions and what the copy effect does
/// besides. Flesh Duplicate ("vanishing 3 if that creature doesn't have vanishing"), Undercover Operative ("a shield counter on it if
/// you control that creature") and Moritte of the Frost ("if it's a creature, it ... has changeling", CR 707.9f,
/// `Game::chars_as_enters`) print one.
pub fn enter_as_copy_judging(
    g: &mut dyn Game,
    entry: &mut Entering,
    candidates: &[ObjectId],
    judge: impl FnOnce(&mut dyn Game, &Entering, ObjectId, Copiable) -> (Copiable, CopyAlso),
    question: &'static Question,
) -> Result<Option<ObjectId>, Suspend> {
    let Some(chosen) = choose_copy_of_one_of(g, entry.controller, entry.object, candidates, question)? else { return Ok(None) };
    // The copied object's copiable values, its own copy effect's exceptions included (CR 707.2, 707.9b), and this copy's
    // exception on top.
    let values = g.copiable_values(chosen);
    let (values, also) = judge(g, entry, chosen, values);
    entry.enter_as_copy_of(chosen, values, also);
    Ok(Some(chosen))
}

/// "Except it's an artifact" of a copy that is nothing else ("it loses all other card types", "it's not a creature"; CR 205.1a,
/// 707.9b): its one card type is artifact, with `also` among its subtypes. It keeps the copied object's supertypes and artifact
/// subtypes (a Vehicle stays one) and loses the subtypes of the card types it lost (the rulings). Imposter Mech (a Vehicle) and
/// Machine God's Effigy print it.
pub fn an_artifact_and_nothing_else(q: &dyn Query, values: Copiable, also: SubtypeSet) -> Copiable {
    let artifact = TypeSet::of(&[CardType::Artifact]);
    let subtypes = copiable_subtypes(q.card(values.card), Some(&values));
    let kept = subtypes.iter().filter(|s| s.card_types().0 & artifact.0 != 0).fold(also, SubtypeSet::with);
    values.typed(artifact, kept)
}

/// "You may have this [permanent] enter as a copy of a [permanent that passes `eligible`] you control, except [`exception`]"
/// (CR 614.1c, 707.2, 707.9): a choice, not a target (CR 608.2d). "You" is the player it enters under (CR 110.2, 614.12), not its
/// owner, and an opponent's permanent is not offered. With nothing to copy nothing is asked. It is the body of
/// `enter_as_copy_of_creature_you_control`; Spark Double (a creature or planeswalker) and Waxen Shapethief (an artifact or a
/// creature) print it with their own filters. `also` is what the copy effect does besides (`enter_as_copy_and`).
pub fn enter_as_copy_of_one_you_control(
    g: &mut dyn Game,
    entry: &mut Entering,
    eligible: fn(&Chars) -> bool,
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
    also: CopyAlso,
) -> Result<(), Suspend> {
    let candidates: Vec<ObjectId> =
        g.permanents_of(entry.controller).into_iter().filter(|&id| id != entry.object && eligible(&g.chars(id))).collect();
    enter_as_copy_and(g, entry, &candidates, exception, also, &COPY_AS_ENTERS).map(|_| ())
}

/// "You may have this creature enter as a copy of a creature you control, except [`exception`]" (CR 614.1c, 707.2, 707.9): a
/// choice, not a target (CR 608.2d). "You" is the player it enters under (CR 110.2, 614.12), not its owner, and an opponent's
/// creature is not offered. With nothing to copy nothing is asked. Glasspool Mimic (a Shapeshifter Rogue in addition) and
/// Chameleon, Master of Disguise (named for himself) print it.
pub fn enter_as_copy_of_creature_you_control(
    g: &mut dyn Game,
    entry: &mut Entering,
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
) -> Result<(), Suspend> {
    enter_as_copy_of_one_you_control(g, entry, |c| c.is(CardType::Creature), exception, CopyAlso::NONE)
}

/// "You may have this creature enter as a copy of a creature you control, except it's a Shapeshifter Rogue in addition to its
/// other types" (CR 614.1c, 707.2, 707.9): `enter_as_copy_of_creature_you_control` with the added types, which become part of the
/// copy's own copiable values, on top of the copied creature's own and any copy exceptions already in them (CR 707.9b). Use it as
/// `CardDef::enters_as_copy`. The types are words of the entering permanent's text (CR 612.1), so what a text change made of them is
/// what a copy of the copy has. Glasspool Mimic and Visage Bandit print it.
pub fn enter_as_copy_of_creature_you_control_and_a_shapeshifter_rogue(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let words = g.words(entry.object);
    enter_as_copy_of_creature_you_control(g, entry, |_, copy| {
        copy.with_subtype(words.subtype(Subtype::Shapeshifter)).with_subtype(words.subtype(Subtype::Rogue))
    })
}

/// What a land that may "enter tapped as a copy" asks: entering as a copy is entering tapped, so the question says both.
const ENTER_TAPPED_AS_A_COPY: Question = Question::new(
    "CopyAsEnters",
    "enter tapped as a copy of a land?",
    "It enters tapped, as a copy of the land you choose next (the only land, if there is one). If you don't, it enters untapped as itself",
    "Choose a land",
    "Enter as itself",
);

/// "You may have this land enter tapped as a copy of [one of `candidates`], except [`exception`]" (CR 614.1c, 707.2, 707.9):
/// `enter_as_copy_and` asked in these words, and the land enters tapped only if this effect has it copy something; if it copies
/// nothing it enters untapped as itself (the rulings). "Tapped" is how the effect has it enter and no exception to the copying
/// (CR 707.9e), so it stays tapped whatever copy effect is applied next. Vesuva (lands on the battlefield) and Echoing Deeps (land cards in
/// graveyards) print it.
pub fn enter_tapped_as_copy_of_one_of(
    g: &mut dyn Game,
    entry: &mut Entering,
    candidates: &[ObjectId],
    exception: impl FnOnce(&dyn Query, Copiable) -> Copiable,
) -> Result<(), Suspend> {
    if enter_as_copy_and(g, entry, candidates, exception, CopyAlso::NONE, &ENTER_TAPPED_AS_A_COPY)?.is_some() {
        entry.tapped = true;
    }
    Ok(())
}

/// Ask `controller` whether the permanent `copying` will copy one of `candidates`, and which one (CR 707.2): "you may choose ...", a
/// choice and not a target (CR 608.2d). With nothing to copy nothing is asked. The question of `enter_as_copy_and`, where the player who
/// will control it as it enters chooses (CR 614.12), not its owner: a Clone reanimated from an opponent's graveyard is its
/// reanimator's choice. Vesuvan Shapeshifter asks it as it is turned face up too.
pub fn choose_copy_of_one_of(
    g: &mut dyn Game,
    controller: PlayerId,
    copying: ObjectId,
    candidates: &[ObjectId],
    question: &'static Question,
) -> Result<Option<ObjectId>, Suspend> {
    if candidates.is_empty() {
        return Ok(None);
    }
    if g.ask(controller, RequestKind::May { source: copying, purpose: Purpose::Ask(question) })? != Answer::Yes {
        return Ok(None);
    }
    let chosen = if candidates.len() == 1 {
        candidates[0]
    } else {
        let ask = RequestKind::ChooseTarget { replacing: None, ability: None, label: "", slot_player: None, together: None,
            source: copying,
            purpose: Purpose::CopyWhich,
            candidates: candidates.iter().map(|&id| Target::Object(id)).collect(),
            optional: false,
            least: 1,
            count: 1,
            any_number: false, obliged: None,
        };
        match g.ask(controller, ask)? {
            Answer::Targets(t) => t.first().and_then(|t| t.object()).unwrap_or(candidates[0]),
            _ => candidates[0],
        }
    };
    Ok(Some(chosen))
}

/// The intervening "if it isn't a token" of "When this creature dies / enters, if it isn't a token, create [tokens that are]
/// copies of it" (CR 603.4, 111.7): of a dies ability, which looks back, judged on the creature as it last existed on the
/// battlefield (CR 603.10a); of an enters ability, on the permanent as it is, or as it last was if it has left. Use as
/// `TriggeredDef::condition`. Sphinx of False Conclusions and Vaultborn Tyrant (dies), Gruff Triplets and The Notary Hobbits
/// (enters) print it.
pub fn not_a_token(q: &dyn Query, asker: &Asker) -> bool {
    !q.obj(asker.source).token
}

/// "Create a token that's a copy of it" (CR 707.2, 111.1) for the ability's controller: `create_token_copies_of_it` once. Sphinx of
/// False Conclusions, Biowaste Blob, Copy Catchers, Council of Reeds and Dreadfeast Demon copy as is; Vaultborn Tyrant's copy is an
/// artifact in addition to its other types.
pub fn create_token_copy_of_it(g: &mut dyn Game, item: &StackItem, exception: fn(&dyn Query, Copiable) -> Copiable) -> Result<(), Suspend> {
    create_token_copies_of_it(g, item, 1, exception)
}

/// "Create `count` tokens that are copies of it" (CR 707.2, 111.1) for the ability's controller, all at once: the copiable values of
/// the ability's object as it last existed (CR 608.2h), with `exception` applied for the copies' exceptions (CR 707.9b), as
/// `enter_as_copy` takes them. Gruff Triplets copies as is; The Notary Hobbits' copies aren't legendary.
pub fn create_token_copies_of_it(g: &mut dyn Game, item: &StackItem, count: u32, exception: fn(&dyn Query, Copiable) -> Copiable) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object);
    let values = exception(g, values);
    g.create_token_copies_of(values, item.controller, count)?;
    Ok(())
}

/// "Create a token that's a copy of [something], [with its exceptions]. Exile that token at the beginning of the next end step"
/// (CR 707.2, 111.1, 603.7, 603.7c): a token with the copiable `values` (the card applies its copy exceptions to them, CR 707.9b)
/// for the ability's controller, and the delayed ability number `ability` of its card (`delayed::exile_subject`) about the token
/// this resolution made, so it exiles that token and not a later permanent (CR 400.7). Reg Barclay, Fidgety Fantasist and Stormsplitter
/// print it.
pub fn create_token_copy_exiled_at_next_end_step(g: &mut dyn Game, item: &StackItem, values: Copiable, ability: u8) -> Result<(), Suspend> {
    let tokens = g.create_token_copies_of(values, item.controller, 1)?;
    crate::delayed::at_next_end_step_about(g, item, ability, &tokens);
    Ok(())
}

/// "Create a token that's a copy of [a card], except it's a [subtype] in addition to its other types" (CR 707.2, 707.9b, 111.1) for
/// `controller`: the copiable values of `card` (an exiled card is copied as it was printed), with the creature type `subtype` as a
/// word of `source`'s text (CR 612) added, and with "it isn't legendary" too when `nonlegendary`. A copy of the token has the
/// exceptions too. The new tokens. The Cloning of Shredder (Mutant, not legendary) and Abyssal Harvester (Nightmare) print it.
pub fn create_token_copy_with_subtype(
    g: &mut dyn Game,
    source: ObjectId,
    controller: PlayerId,
    card: ObjectId,
    subtype: Subtype,
    nonlegendary: bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let word = g.words(source).subtype(subtype);
    let mut values = g.copiable_values(card);
    if nonlegendary {
        values = values.nonlegendary();
    }
    g.create_token_copies_of(values.with_subtype(word), controller, 1)
}

/// "A copy of that card, except it's a [power]/[toughness] [color] [creature type]" (CR 707.2, 707.9b): the copiable values of
/// `card`, as it is or as it last existed (CR 608.2h), with the exception's. It names no card type, so its creature type is
/// `subtype` instead of the card's, and its card types and other subtypes are the card's still (CR 205.1a, `Copiable::creature_typed`);
/// it is `colors` (Grist, the Plague Swarm's tokens are black and green) instead of its colors, with base power and toughness
/// `power`/`toughness`, and keeps its name, mana cost, supertypes (a legendary card gives a legendary token) and abilities.
/// The creature type and the colors are words of the text of the ability of `source` that resolves (CR 612). A copy of the copy has
/// the exception too. The Scarab God, God-Pharaoh's Gift, Hashaton, Scarab's Fist and Hour of Eternity ("a 4/4 black Zombie")
/// and Croaking Counterpart ("a 1/1 green Frog") print it.
pub fn copy_except_its_a(
    q: &dyn Query,
    source: ObjectId,
    card: ObjectId,
    subtype: Subtype,
    colors: ColorSet,
    power: i32,
    toughness: i32,
) -> Copiable {
    let words = q.words(source);
    q.copiable_values(card).creature_typed(SubtypeSet::of(&[words.subtype(subtype)])).colored(words.colors(colors)).sized(power, toughness)
}

/// "Exile [`card`]. [If you exiled it this way,] create a token that's a copy of it, except ..." (CR 701.13, 707.2, 111.1): `values`
/// are the copiable values of the card where it was, the exception's included, read before this exiles it, and the token is the
/// controller's of `item`. If the card did not reach exile (a replacement effect, CR 608.2c), nothing is copied. Ardyn, the
/// Usurper, and The Scarab God through `exile_first_target_creature_card_and_create_token_copy_except_its_a`, print it.
pub fn exile_and_create_token_copy(g: &mut dyn Game, item: &StackItem, card: ObjectId, values: Copiable) -> Result<(), Suspend> {
    let exiled = g.exile_all(&[card]);
    g.create_token_copies_of(values, item.controller, exiled.len() as u32)?;
    Ok(())
}

/// "Exile [the first target creature card]. Create a token that's a copy of it, except it's a [power]/[toughness] [color]
/// [creature type]": `copy_except_its_a` of the card as it was printed in the graveyard, through `exile_and_create_token_copy`.
/// With no legal target left nothing happens (CR 608.2b). The Scarab God and Lazotep Quarry (both a 4/4 black Zombie) print it.
pub fn exile_first_target_creature_card_and_create_token_copy_except_its_a(
    g: &mut dyn Game,
    item: &StackItem,
    subtype: Subtype,
    colors: ColorSet,
    power: i32,
    toughness: i32,
) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let values = copy_except_its_a(g, item.object, card, subtype, colors, power, toughness);
    exile_and_create_token_copy(g, item, card, values)
}

/// "Copy [an object]. You may cast the copy without paying its mana cost" (CR 707.12, 118.9, 608.2g): the copy is made where `of` is, and
/// is of it as it last existed (`Game::create_copy`), owned by `player`. It is cast while the effect resolves, whatever its
/// timing (CR 608.2g), if it has a legal target and `player` says yes; one that is not cast, because it could not be or was not
/// wanted, stays where it is and ceases to exist (CR 707.10a, 704.5e). Shiko, Paragon of the Way and Spellweaver Helix print it.
pub fn may_cast_a_copy_without_paying(g: &mut dyn Game, player: PlayerId, of: ObjectId) -> Result<(), Suspend> {
    casts_a_copy_without_paying(g, player, of).map(|_| ())
}

/// `may_cast_a_copy_without_paying`, saying whether the copy was cast, for an "if you do" (CR 608.2c): false when it could not be
/// cast, was declined or the player gave the cast up (CR 734.1). Soundwave, Sonic Spy prints it.
pub fn casts_a_copy_without_paying(g: &mut dyn Game, player: PlayerId, of: ObjectId) -> Result<bool, Suspend> {
    match g.create_copy(of, player) {
        Some(copy) => casts_this_copy_without_paying(g, player, copy),
        None => Ok(false),
    }
}

/// "Create a copy of this object in exile. You may cast the copy without paying its mana cost" (CR 707.12, 702.192a):
/// `may_cast_a_copy_without_paying` for a text that names exile, whatever zone the object is in. Paradigm prints it.
pub(crate) fn may_cast_a_copy_in_exile_without_paying(g: &mut dyn Game, player: PlayerId, of: ObjectId) -> Result<(), Suspend> {
    match g.create_copy_in_exile(of, player) {
        Some(copy) => casts_this_copy_without_paying(g, player, copy).map(|_| ()),
        None => Ok(()),
    }
}

/// "Create a copy of the card with the noted name. You may cast the copy without paying its mana cost" (CR 707.14, 608.2g):
/// `may_cast_a_copy_without_paying` for a card noted in a graveyard, of which the copy is as it last existed there, and where it is made
/// and cast from (CR 608.2h). Magar of the Magic Strings prints it.
pub fn may_cast_a_copy_of_the_card_noted_without_paying(g: &mut dyn Game, player: PlayerId, card: CardId) -> Result<(), Suspend> {
    match g.create_copy_of_card(card, player, ZoneKind::Graveyard) {
        Some(copy) => casts_this_copy_without_paying(g, player, copy).map(|_| ()),
        None => Ok(()),
    }
}

fn casts_this_copy_without_paying(g: &mut dyn Game, player: PlayerId, copy: ObjectId) -> Result<bool, Suspend> {
    if g.could_cast_during_resolution_by(copy, player) && g.ask(player, RequestKind::May { source: copy, purpose: Purpose::CastCopyFree })? == Answer::Yes {
        return g.cast_during_resolution_as(copy, CastTerms { instead: Some(ManaCost::ZERO), caster: Some(player), ..CastTerms::default() });
    }
    Ok(false)
}

/// "Exile target [card]. Copy it. You may cast the copy without paying its mana cost" (CR 400.7, 707.12, 608.2g): the first target is
/// exiled (a new object) and "it" is the card in exile, copied there and cast as `may_cast_a_copy_without_paying` says. With the
/// target gone, or none chosen ("up to one"), nothing is exiled or copied (CR 608.2b). Shiko, Paragon of the Way, Roving Actuator and
/// Reenact the Crime print it.
pub fn exile_first_target_and_may_cast_a_copy_without_paying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    may_cast_a_copy_without_paying(g, item.controller, exiled)
}

/// "Copy each card exiled with this [permanent]. You may cast any number of the copies without paying their mana costs"
/// (CR 607.2a, 707.12, 608.2g): the cards are those this object's linked ability has exiled, so a permanent that left and came
/// back has none of the old one's (CR 400.7). Each is copied in exile and the copies are cast one at a time, in any order, as the
/// ability resolves; one not cast ceases to exist (CR 704.5e). Arcane Bombardment and Wizard's Spellbook print it.
pub fn cast_copies_of_the_cards_exiled_with(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let copies: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter_map(|card| g.create_copy(card, you)).collect();
    crate::choose::cast_any_number_free(g, you, item.object, &copies)
}

/// "Copy it. You may cast the copy" (CR 707.12, 608.2g): `may_cast_a_copy_without_paying` with every cost paid (CR 601.2f-h), its mana
/// cost or an alternative cost it has, and an {X} chosen as it is cast. It is cast as the effect resolves or not at all; a copy not
/// cast ceases to exist (CR 707.10a, 704.5e). Whether the copy was cast comes back, for an "if you do" (CR 608.2c): false
/// when it could not be cast, was declined or the player gave the cast up (CR 734.1). Founding the Third Path's chapter III, Q,
/// Stacking the Deck and Kaervek, the Punisher print it.
pub fn may_cast_a_copy_paying_costs(g: &mut dyn Game, player: PlayerId, of: ObjectId) -> Result<bool, Suspend> {
    may_cast_a_copy_with(g, player, of, CastTerms::default())
}

/// `may_cast_a_copy_paying_costs` of the copy itself, `copy`, on `terms` of the card's own: "You may cast the copy". Garth One-Eye asks it
/// of a copy of a card known by its name alone (`Game::create_copy_of_card`), God-Eternal Kefnet of one that "costs {2} less to cast".
pub fn may_cast_this_copy(g: &mut dyn Game, player: PlayerId, copy: ObjectId, terms: CastTerms) -> Result<bool, Suspend> {
    // Its costs paid, X announced: a ban some X lifts lets it be begun (CR 601.3a).
    let terms = CastTerms { caster: Some(player), ..terms };
    if !g.cast_ways_during_resolution_as(copy, terms).is_empty() && g.ask(player, RequestKind::May { source: copy, purpose: Purpose::Cast })? == Answer::Yes {
        let ways = g.cast_ways_during_resolution_as(copy, terms);
        let way = crate::choose::cast_way(g, player, copy, ways)?.map(|w| w.way);
        return g.cast_during_resolution_as(copy, CastTerms { way, ..terms });
    }
    Ok(false)
}

/// "Copy it. You may cast the copy by paying `cost` rather than paying its mana cost" (CR 707.12, 118.9, 608.2g):
/// `may_cast_a_copy_paying_costs` with `cost` for its mana cost, so no other alternative cost may be paid (CR 118.9a) and an {X} in
/// the mana cost is 0 (CR 107.3b); additional costs are still paid. Wizard's Spellbook ({1}) and Blue Mage's Cane ({3}) print it.
pub fn may_cast_a_copy_for(g: &mut dyn Game, player: PlayerId, of: ObjectId, cost: ManaCost) -> Result<bool, Suspend> {
    may_cast_a_copy_with(g, player, of, CastTerms { instead: Some(cost), ..CastTerms::default() })
}

fn may_cast_a_copy_with(g: &mut dyn Game, player: PlayerId, of: ObjectId, terms: CastTerms) -> Result<bool, Suspend> {
    match g.create_copy(of, player) {
        Some(copy) => may_cast_this_copy(g, player, copy, terms),
        None => Ok(false),
    }
}

const COPY_THE_EXILED_CARD: Question = Question::new("Copy", "copy the exiled card?", "If you do, you may then cast the copy without paying its mana cost", "Copy it", "Don't copy");

/// "You may copy the exiled card. If you do, you may cast the copy without paying its mana cost" (CR 707.12, 608.2g): the cards
/// exiled with the source (CR 607.2a), still there as the ability resolves, whether or not the source is (the rulings). With no such
/// card (it has left exile, CR 400.7) nothing is copied. An imprint that triggered more than once (Panharmonicon, CR 603.2d) exiles a
/// card with each instance, and "the exiled card" is then each of them (CR 607.3): one "you may" copies them all, and each copy may be
/// cast in any order, none, some or all, without paying its mana cost (CR 707.12a); a copy not cast ceases to exist (CR 707.10a, 704.5e).
/// Isochron Scepter's activated ability and Spellbinder's combat damage trigger print it.
pub fn copy_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    if exiled.is_empty() || !crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&COPY_THE_EXILED_CARD))? {
        return Ok(());
    }
    let copies: Vec<ObjectId> = exiled.into_iter().filter_map(|card| g.create_copy(card, item.controller)).collect();
    crate::choose::cast_any_number_free(g, item.controller, item.object, &copies)
}

/// "X is the mana value of that card", the exiled card (CR 107.3c, 202.3), read as the total cost is determined (CR 601.2f, 602.2b).
/// With several cards exiled with the source, X is the sum of their mana values (CR 607.3). With none, X is undefined and can't be
/// paid (the Prototype Portal ruling), which is the ability's condition to state (`triggers::a_card_is_exiled_with_this`). Soul
/// Foundry and Prototype Portal print it.
pub fn exiled_card_mana_value(q: &dyn Query, asker: &Asker, _: &[Target]) -> u32 {
    q.exiled_with(q.linked_to(asker)).iter().map(|&card| q.mana_value(card)).sum()
}

/// "Create a token that's a copy of the exiled card" (CR 707.2, 111.1): one token of each card exiled with the source (CR 607.2a,
/// 607.3), all together, for the ability's controller, whether or not the source is still there. Nothing if the card has left exile
/// (the rulings). Soul Foundry and Prototype Portal print it.
pub fn create_token_copy_of_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let copies: Vec<(Copiable, PlayerId)> = g.exiled_with(g.linked(item)).into_iter().map(|card| (g.copiable_values(card), item.controller)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

/// "Create a token that's a copy of target [permanent]" (CR 707.2, 111.1): the copiable values of the first target, for
/// the ability's or spell's controller. Nothing happens if that target is no longer legal (CR 608.2b). Esika's Chariot,
/// Octomancer, Cackling Counterpart, Caretaker's Talent, City of Death, Flash Photography and Three Steps Ahead print it.
pub fn create_token_copy_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(target) = crate::targets::object(g, item, 0) {
        g.create_token_copies(target, item.controller, 1)?;
    }
    Ok(())
}

/// "Create a tapped token that's a copy of target token" (CR 707.2, 111.1): `create_token_copy_of_target` for a token that is put onto
/// the battlefield tapped, never untapped first (CR 614.1c). Replicator and Romana II print it.
pub fn create_tapped_token_copy_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(target);
    g.create_token_copies_tapped(values, item.controller, 1, true)?;
    Ok(())
}

/// "Create a token that's a copy of [the target], except it has haste. Sacrifice it at the beginning of the next end step"
/// (CR 707.2, 707.9a, 111.1, 603.7): the first target's copiable values as the ability resolves, with haste as the
/// exception (so a copy of the token has haste too, and is not sacrificed: the rulings), for the ability's controller. The
/// delayed ability is the `delayed` list's ability number `ability` of `card` (the face that prints the ability: Reflection
/// of Kiki-Jiki is a back face), about every token the resolution made (CR 603.7c: a replacement that makes more makes each
/// of them sacrificed). Nothing if the target is no longer legal (CR 608.2b). Kiki-Jiki, Mirror Breaker and Reflection of
/// Kiki-Jiki print it.
pub fn create_hasty_token_copy_sacrificed_at_end_step(g: &mut dyn Game, item: &StackItem, card: CardId, ability: u8) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(creature).with_keyword(Keyword::Haste);
    let tokens = g.create_token_copies_of(values, item.controller, 1)?;
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::End, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(card, ability),
        &tokens,
    );
    Ok(())
}

/// "Create a token that's a copy of [it][, except ...]. That token gains haste[ until end of turn]. Sacrifice it at the beginning of
/// the next end step." (CR 707.2, 707.9b, 613.1f, 603.7c): the token has the copiable `values` (what it copies as it is now, with any
/// exception the text states), and its haste is a separate effect on the token lasting `haste` (CR 611.2a), not a copiable value, so a
/// copy of the token doesn't have it (unlike `create_hasty_token_copy_sacrificed_at_end_step`'s exception). Each sentence ends where
/// the text's does (CR 608.2c). The delayed ability is the `delayed` list's ability number `ability` of the resolving ability's card,
/// `SACRIFICE_IT_AT_END_STEP`, about every token made (CR 603.7c). Blastoneuron, Cadric, Soul Kindler and Chrome Dome (haste with no
/// duration), Gray and
/// Adira, Forever Joined (except it isn't legendary) and Molten Duplication (except it's an artifact in addition to its other types;
/// both until end of turn) print it.
pub fn create_token_copy_with_haste_sacrificed_at_end_step(g: &mut dyn Game, item: &StackItem, values: Copiable, haste: Duration, ability: u8) -> Result<(), Suspend> {
    let tokens = create_token_copy_with_haste(g, item, values, haste)?;
    crate::delayed::at_next_end_step_about(g, item, ability, &tokens);
    Ok(())
}

/// "Create a token that's a copy of [the first target]. It gains haste. Sacrifice it at the beginning of the next end step." as an
/// ability's whole effect (`create_token_copy_with_haste_sacrificed_at_end_step`, the haste with no duration, the delayed ability the
/// card's first): the target's copiable values as the ability resolves; nothing if the target is no longer legal (CR 608.2b). Chrome
/// Dome and Orthion, Hero of Lavabrink print it.
pub fn create_copy_of_target_with_haste_sacrificed_at_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(target);
    create_token_copy_with_haste_sacrificed_at_end_step(g, item, values, Duration::Indefinite, 0)
}

/// "Create a token that's a copy of [it][, except ...]. It gains haste[ until end of turn]." (CR 707.2, 707.9b, 613.1f, 611.2a): the
/// token has the copiable `values`, and its haste is a separate effect on the token lasting `haste`, not a copiable value. Each
/// sentence ends where the text's does (CR 608.2c). The tokens made (a replacement may make more), for what the rest of the text does
/// to them. Chrome Dome, Blastoneuron, Dollhouse of Horrors, Esper Terra, God-Pharaoh's Gift, Gray and Adira, Forever Joined, Helm of
/// the Host and Molten Duplication print it.
pub fn create_token_copy_with_haste(g: &mut dyn Game, item: &StackItem, values: Copiable, haste: Duration) -> Result<Vec<ObjectId>, Suspend> {
    create_token_copies_with_haste(g, item, values, haste, 1)
}

/// `create_token_copy_with_haste` making `count` tokens, all at once: "Create five tokens that are copies of [it]. They gain haste."
/// Orthion, Hero of Lavabrink prints it.
pub fn create_token_copies_with_haste(
    g: &mut dyn Game,
    item: &StackItem,
    values: Copiable,
    haste: Duration,
    count: u32,
) -> Result<Vec<ObjectId>, Suspend> {
    let tokens = g.create_token_copies_of(values, item.controller, count)?;
    g.end_sentence();
    // "That token gains haste" and "They gain haste" are one instruction, applying to every token made (CR 608.2c).
    g.one_instruction(&mut |g| {
        for &token in &tokens {
            g.add_effect(item.object, token, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), haste);
        }
        Ok(())
    })?;
    g.end_sentence();
    Ok(tokens)
}

/// "Create a token that's a copy of [it][, except ...]. That token gains haste. Exile it at the beginning of the next end step." (CR 707.2,
/// 613.1f, 603.7c): `create_token_copy_with_haste` with a haste of no duration, then the delayed ability, the `delayed` list's ability
/// number `ability` of the resolving ability's card, with `delayed::exile_subject`, about every token made. Neither is a copiable value, so
/// a copy of the token has no haste and is not exiled. Cogwork Assembler, Felhide Spiritbinder, Flameshadow Conjuring, Molten Echoes and
/// Saheeli Rai print it.
pub fn create_token_copy_with_haste_exiled_at_end_step(g: &mut dyn Game, item: &StackItem, values: Copiable, ability: u8) -> Result<(), Suspend> {
    let tokens = create_token_copy_with_haste(g, item, values, Duration::Indefinite)?;
    crate::delayed::at_next_end_step_about(g, item, ability, &tokens);
    Ok(())
}

/// "For each of them, create a token that's a copy of it. Those tokens gain haste. Exile them at the beginning of the next end step."
/// (CR 707.2, 608.2c, 613.1f, 603.7c): one token of each of `copies`, all at once, so that each sees the others enter (CR 603.6a). The
/// haste and the delayed ability are those of `create_token_copy_with_haste_exiled_at_end_step`. Dominion Infiltration, Hate Mirage,
/// Kindred Charge, Mirror March and Saheeli, the Gifted print it.
pub fn create_token_copies_with_haste_exiled_at_end_step(
    g: &mut dyn Game,
    item: &StackItem,
    copies: &[(Copiable, PlayerId)],
    ability: u8,
) -> Result<(), Suspend> {
    let tokens = g.create_token_copies_together(copies)?;
    g.end_sentence();
    instruction(g, |g| {
        for &token in &tokens {
            effects::gain_haste(g, item.object, token);
        }
    });
    g.end_sentence();
    crate::delayed::at_next_end_step_about(g, item, ability, &tokens);
    Ok(())
}

/// "For each creature target player controls, create a token that's a copy of that creature[, except ...]" (CR 707.2, 707.9, 111.1): the
/// creatures the first target controls as the spell resolves, each copied as it is with `exception` applied (a token's original
/// characteristics, a face-down creature's face-down values, CR 707.2), the tokens created together so that each sees the others enter
/// (CR 603.6a), under the spell's controller. Nothing if the player is no longer a legal target (CR 608.2b). Clone Legion and Face
/// Yourself print it.
pub fn copy_each_creature_target_player_controls(
    g: &mut dyn Game,
    item: &StackItem,
    exception: impl Fn(Copiable) -> Copiable,
) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let mut creatures = g.permanents_of(player);
    creatures.retain(|&id| g.chars(id).is(CardType::Creature));
    let copies: Vec<(Copiable, PlayerId)> = creatures.into_iter().map(|id| (exception(g.copiable_values(id)), item.controller)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

/// The delayed ability of `create_hasty_token_copy_sacrificed_at_end_step`, for the card's `delayed` list: "Sacrifice it",
/// each token it carries that is still on the battlefield under its controller (`delayed::sacrifice_created`).
pub const SACRIFICE_IT_AT_END_STEP: AbilityDef =
    delayed_trigger(crate::delayed::sacrifice_created, "Sacrifice it at the beginning of the next end step.");

/// The ability a token copy has by the copy's exception (CR 707.9a): "At the beginning of the end step, sacrifice this token." Not
/// a card anyone plays: a definition for the exception's ability to be referred to by. It is part of the copy's copiable values
/// (CR 707.9a), so a copy of the token has it too. The card file listing it in its `EXTRA` is the one that uses
/// `create_token_copy_with_haste_and_sacrifice`.
pub static SACRIFICE_THIS_TOKEN_EXCEPTION: CardDef = CardDef {
    name: "Token copy exception (sacrifice this token)",
    abilities: &[triggered(
        crate::triggers::EACH_END_STEP,
        crate::effects::sacrifice_self,
        "At the beginning of the end step, sacrifice this token.",
    )],
    ..CardDef::BLANK
};

/// "Create a token that's a copy of [the first target], except it has haste and 'At the beginning of the end step, sacrifice this
/// token'" (CR 707.2, 707.9a, 111.1): the target as it is as the spell or ability resolves, under the resolving object's
/// controller, with both exceptions part of its copiable values. Nothing if the target is no longer legal (CR 608.2b). Kindle the
/// Inner Flame, Electroduplicate and Chandra, Flameshaper print it.
pub fn create_token_copy_with_haste_and_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let exception = AbilityRef { card: g.card_id(&SACRIFICE_THIS_TOKEN_EXCEPTION), index: 0 };
    let copy = g.copiable_values(creature).with_keyword(Keyword::Haste).with_ability(exception);
    g.create_token_copies_together(&[(copy, item.controller)])?;
    Ok(())
}

/// "Copy that spell. You may choose new targets for the copy" (CR 707.10, 707.10c) for a trigger about the spell that was cast
/// (`Fired::about` the spell): the copy is not cast, and is made from its last-known information if the spell has left the stack
/// (CR 608.2h). Leyline of Resonance, Loki Laufeyson and Jace Reawakened print it.
pub fn copy_the_cast_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spell = item.subject.object().expect("the cast spell");
    g.copy_spell(spell, item.controller, true)?;
    Ok(())
}

/// "You may copy that spell. You may choose new targets for the copy": `copy_the_cast_spell` if the ability's controller says so as
/// it resolves (CR 608.2d). Chancellor of Tales and Invocation of the Founders print it.
pub fn may_copy_the_cast_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if crate::effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        copy_the_cast_spell(g, item)?;
    }
    Ok(())
}

/// "You may pay {N}. If you do, copy that spell. You may choose new targets for the copy" (CR 707.10, 707.10c, 118.12): the ability's
/// controller decides as it resolves whether to pay `payment` (CR 608.2d), and only a payment made copies the spell, with
/// `copy_the_cast_spell`'s choice of new targets. Reflective Golem, Mirari, Cloven Casting, Riku of Two Reflections and Rowan,
/// Scholar of Sparks's emblem print it.
pub fn may_pay_then_copy_the_cast_spell(g: &mut dyn Game, item: &StackItem, payment: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, payment, &PAY_TO_COPY_THAT_SPELL)? {
        copy_the_cast_spell(g, item)?;
    }
    Ok(())
}

const PAY_TO_COPY_THAT_SPELL: Question =
    Question::new("CopySpell", "pay {cost} to copy that spell?", "You may choose new targets for the copy", "Pay {cost}", "Don't pay");

const COPY_THIS_SPELL: Question = Question::new("CopySpell", "copy this spell?", "You may choose a new target for the copy", "Copy it", "Don't copy").no_default();

const PAY_FOR_THE_CHOICE_TO_COPY: Question =
    Question::new("CopySpell", "pay {cost} to copy {subject}?", "Once you have paid, you choose whether to copy it", "Pay {cost}", "Don't copy");

/// "[That player] may copy this spell and may choose a new target for that copy" (CR 707.10, 707.10c, 608.2d) as the spell resolves:
/// `player` decides, and the copy is theirs, with their own choice of new target, so its own text offers the next copy to whoever it
/// is about. The caller reads who that is before the spell can change it, and offers it only once what the text asks first was done.
/// Chain of Acid, Chain of Plasma, Chain of Silence, Chain of Smog and Chain of Vapor print it.
pub fn may_copy_this_spell(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<(), Suspend> {
    if crate::effects::ask_may(g, player, item.object, Purpose::Ask(&COPY_THIS_SPELL))? {
        g.copy_spell(item.object, player, true)?;
    }
    Ok(())
}

/// "[That player] may pay {cost}. If the player does, they may copy this spell and may choose a new target for that copy" (CR 118.12,
/// 608.2d, 707.10c): paying and copying are two choices, so a player who has paid may still decline the copy (`may_copy_this_spell`).
/// Chain Lightning, Chain Stasis and String of Disappearances print it.
pub fn may_pay_then_may_copy_this_spell(g: &mut dyn Game, item: &StackItem, player: PlayerId, payment: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, player), item.object, payment, &PAY_FOR_THE_CHOICE_TO_COPY)? {
        may_copy_this_spell(g, item, player)?;
    }
    Ok(())
}

/// `copy_the_cast_spell` made `times` times, "copy it twice" or "copy it for each [...]" (CR 707.10, 707.10c): every copy is its own
/// copy of the spell, not cast, with its own choice of new targets, and none is made when `times` is zero. Summon: G.F. Cerberus's
/// chapter III (twice) and Thousand-Year Storm (once for each other instant and sorcery cast before it) print it.
pub fn copy_the_cast_spell_times(g: &mut dyn Game, item: &StackItem, times: u32) -> Result<(), Suspend> {
    let spell = item.subject.object().expect("the cast spell");
    g.copy_spell_times(spell, item.controller, true, times)?;
    Ok(())
}

/// `copy_the_cast_spell_times` with the number the delayed ability carries (`delayed::watch_for_the_next_carrying`, CR 603.7): how many
/// copies was settled as the spell or ability that set it up resolved, so nothing that happens before the cast changes it. Sea Gate
/// Stormcaller and Storm King's Thunder set one up.
pub fn copy_the_cast_spell_times_carried(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(ChosenValue::Number(times)) = item.chosen else { unreachable!("the delayed ability carries how many copies it makes") };
    copy_the_cast_spell_times(g, item, times)
}

/// "Copy target [activated or triggered] ability [...]. You may choose new targets for the copy." (CR 707.10, 707.10c) for a spell or
/// ability whose target 0 is the ability: the copy is neither activated nor triggered. With the ability no longer there it does nothing (CR
/// 608.2b). Strionic Resonator, Virtue of Knowledge and Weaver of Harmony print it.
pub fn copy_target_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_ability(item.target(0), item.controller, true)?;
    Ok(())
}

/// "Copy that ability. You may choose new targets for the copy." (CR 707.10, 707.10c) for a trigger about the ability that was activated
/// (`Fired::about`, `triggers::activated_ability_on_stack`): it is copied as it last was on the stack if it has left it. Pit Automaton,
/// The Enigma Jewel and Dynaheir, Invoker Adept print it.
pub fn copy_the_activated_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_ability(item.subject, item.controller, true)?;
    Ok(())
}

const PAY_TO_COPY: Question =
    Question::new("Pay", "pay {cost} to copy that ability?", "You may choose new targets for the copy", "Pay {cost}", "Don't pay");

/// "You may pay [`cost`]. If you do, copy that ability. You may choose new targets for the copy." (CR 118.12, 707.10, 707.10c) for a
/// trigger about the ability that was activated: paid once at most, as it resolves. Rings of Brighthearth ({2}), Kurkesh, Onakke
/// Ancient ({R}) and Battlemage's Bracers ({1}) print it.
pub fn may_pay_to_copy_the_activated_ability(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost, &PAY_TO_COPY)? {
        copy_the_activated_ability(g, item)?;
    }
    Ok(())
}

/// "Copy that spell or ability. You may choose new targets for the copy." (CR 707.10, 707.10c) for a trigger about a spell that was
/// cast or an ability that was activated: as it is on the stack, or as it last was there. Bill Potts, Magus Lucea Kane, Sunken
/// Palace and Unbound Flourishing print it.
pub fn copy_that_spell_or_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy_that_spell_or_ability_times(g, item, 1)
}

/// `copy_that_spell_or_ability` made `times` times: "copy that spell or ability twice. You may choose new targets for the copies."
/// Repeated Reverberation prints it.
pub fn copy_that_spell_or_ability_times(g: &mut dyn Game, item: &StackItem, times: u32) -> Result<(), Suspend> {
    if let Target::Object(spell) = item.subject {
        g.copy_spell_times(spell, item.controller, true, times)?;
        return Ok(());
    }
    for _ in 0..times {
        g.copy_ability(item.subject, item.controller, true)?;
    }
    Ok(())
}

/// Whether the spell a trigger condition is about could target something that `counts`: "if you control one or more other
/// creatures that spell could target" (CR 603.4, 707.10d), read with `copy_choosing_one_it_could_target` for the effect. `counts`
/// leaves out what the text's "other" does. Beamsplitter Mage prints it.
pub fn could_target_one(q: &dyn Query, spell: ObjectId, counts: impl Fn(&dyn Query, Target) -> bool) -> bool {
    q.things_it_could_target(Target::Object(spell)).into_iter().any(|t| counts(q, t))
}

/// "Choose one of those [creatures]. Copy that spell. The copy targets the chosen creature." (CR 608.2d, 707.10) for a trigger about
/// the spell: of what it could target, one that `counts`, which the controller chooses as the ability resolves; every
/// target of the copy is that one. With none left nothing is copied (CR 603.4). Beamsplitter Mage prints it.
pub fn copy_choosing_one_it_could_target(g: &mut dyn Game, item: &StackItem, counts: impl Fn(&dyn Query, Target) -> bool) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let mut among = g.things_it_could_target(item.subject);
    among.retain(|&t| counts(&*g, t));
    if let Some(chosen) = crate::choose::one_target(g, item.controller, item.object, among, "target of the copy")? {
        g.copy_spell_targeting(spell, item.controller, chosen)?;
    }
    Ok(())
}

/// "Copy target [...] spell [you control]. You may choose new targets for the copy" (CR 707.10, 707.10c) for a spell or ability whose
/// target 0 is the spell: the copy is created on the stack above it and is not cast; a permanent spell's copy becomes a token as
/// it resolves (CR 707.10a, 111.1). With the target gone it does nothing (CR 608.2b). Choreographed Sparks, Lutri, the
/// Spellchaser and Slick Imitator print it.
pub fn copy_target_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.copy_spell(spell, item.controller, true)?;
    Ok(())
}

/// "Choose target spell that targets only a single [thing]. Copy that spell for each other [thing] it could target" (CR 707.10d):
/// `copy_for_each_it_could_target` for what is other than the one the spell or ability `original` targets, which its text names.
/// Radiant Performer and Radiate print it. Where the text names the object it is on ("targets only Zada"), "other" leaves out that
/// one alone (CR 201.5), and `copy_for_each_it_could_target` is the function to call.
pub fn copy_for_each_other_it_could_target(
    g: &mut dyn Game,
    item: &StackItem,
    original: Target,
    counts: impl Fn(&dyn Query, Target) -> bool,
) -> Result<(), Suspend> {
    let its_target = crate::targets::single_target(g, original);
    copy_for_each_it_could_target(g, item, original, |q, t| Some(t) != its_target && counts(q, t))
}

/// "Copy that spell [or ability] for each [other creature you control] it could target. Each copy targets a different one of those"
/// (CR 707.10, 707.10d): of what `original`, a spell or an ability, could target as this is done (CR 608.2h), each that `counts`,
/// what it targets now not left out. The resolving object's controller controls every copy and says which comes when, so the last
/// one put onto the stack resolves first and the original after them all (the rulings). Zada, Hedron Grinder prints it.
pub fn copy_for_each_it_could_target(
    g: &mut dyn Game,
    item: &StackItem,
    original: Target,
    counts: impl Fn(&dyn Query, Target) -> bool,
) -> Result<(), Suspend> {
    copy_for_each_it_could_target_for(g, item, item.controller, original, counts)
}

/// `copy_for_each_it_could_target` where another player makes the copies ("that player copies that spell", CR 707.10, 707.10d):
/// `copier` controls them and says the order they are put onto the stack. Mirrorwing Dragon prints it.
pub fn copy_for_each_it_could_target_for(
    g: &mut dyn Game,
    item: &StackItem,
    copier: PlayerId,
    original: Target,
    counts: impl Fn(&dyn Query, Target) -> bool,
) -> Result<(), Suspend> {
    let mut others = g.things_it_could_target(original);
    others.retain(|&t| counts(&*g, t));
    let ordered = in_the_order_of(g, copier, item.object, others, "target of the next copy, the last one resolving first")?;
    g.copy_targeting_each(original, copier, &ordered)
}

/// `things`, one for each copy the resolving `item` makes, in the order its controller says the copies are put onto the stack, the last
/// one resolving first (CR 405.3, 608.2f; Display of Power's ruling: "you can put the copies on the stack in any order"): asked for each
/// but the last, `label` saying what is chosen. Ulalek, Fused Atrocity orders the abilities it copies
/// by it; the copies of several spells are ordered by `Game::copy_spells_times`.
pub fn in_the_order_copied(g: &mut dyn Game, item: &StackItem, things: Vec<Target>, label: &'static str) -> Result<Vec<Target>, Suspend> {
    in_the_order_of(g, item.controller, item.object, things, label)
}

/// `in_the_order_copied`, `player` saying which comes when.
fn in_the_order_of(g: &mut dyn Game, player: PlayerId, source: ObjectId, mut things: Vec<Target>, label: &'static str) -> Result<Vec<Target>, Suspend> {
    let mut ordered = Vec::new();
    while things.len() > 1 {
        let Some(next) = crate::choose::one_target(g, player, source, things.clone(), label)? else { break };
        things.retain(|&t| t != next);
        ordered.push(next);
    }
    ordered.append(&mut things);
    Ok(ordered)
}

/// "Copy target [...] spell you control", where the text gives no new targets: the copy keeps those of the spell, target 0 (CR 707.10,
/// 707.10c), and a permanent spell's copy becomes a token as it resolves (CR 608.3f). With the target gone it does nothing (CR 608.2b).
/// Drafna, Founder of Lat-Nam and Lithoform Engine print it.
pub fn copy_target_spell_as_it_is(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.copy_spell(spell, item.controller, false)?;
    Ok(())
}

/// "Copy target [...] spell twice. You may choose new targets for the copies" (CR 707.10, 707.10c): `copy_target_spell` made twice by one
/// instruction, each copy with its own choice of new targets. Echo Mage and Venser, Fervent Forger print it.
pub fn copy_target_spell_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.copy_spell_times(spell, item.controller, true, 2)?;
    Ok(())
}

/// "Copy it, except the copy isn't legendary", of the spell a triggered ability is about (CR 707.10): the exception is part of the
/// copy's copiable values (CR 707.9b, 707.2), so the token a permanent spell's copy becomes as it resolves (CR 608.3f) is not legendary
/// either. The text lets nobody choose new targets for it (CR 707.10c). The Clone Saga and The Sixth Doctor print it.
pub fn copy_that_spell_nonlegendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let values = g.copiable_values(spell).nonlegendary();
    g.copy_spell_as(spell, item.controller, false, values)?;
    Ok(())
}

/// "Copy that spell", of the spell a triggered ability is about. The text gives no new targets, so the copy keeps the spell's
/// (CR 707.10). It is not cast, so it sets nothing off (CR 707.10), and a copy of a permanent spell becomes a token as it
/// resolves (CR 608.3f). Double Down, Reflections of Littjara and Case of the Shifting Visage print it.
pub fn copy_that_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    g.copy_spell(spell, item.controller, false)?;
    Ok(())
}

/// "Copy that spell and you may choose new targets for the copy. If the copy is a permanent spell, it gains haste and
/// \"[`gained`]\"" (CR 707.10, 707.10c): the copy gains both by an effect, which goes on applying to the token it becomes
/// (CR 400.7a, 611.2a); neither is part of its copiable values, so a copy of the token has neither. Mizzix, Replica Rider and
/// Nalfeshnee print it.
pub fn copy_spell_whose_permanent_copy_gains_haste_and(
    g: &mut dyn Game,
    source: ObjectId,
    spell: ObjectId,
    copier: PlayerId,
    gained: AbilityRef,
) -> Result<(), Suspend> {
    let copies = g.copy_spell_times(spell, copier, true, 1)?;
    g.one_instruction(&mut |g| {
        for &copy in &copies {
            if crate::targets::is_permanent_card(&g.chars(copy)) {
                effects::gain_haste(g, source, copy);
                g.add_effect(source, copy, EffectKind::AddAbility(gained), Duration::Indefinite);
            }
        }
        Ok(())
    })
}

/// What `each_may_copy_the_spell` asks each player.
const COPY_THAT_SPELL: Question =
    Question::new("CopySpell", "copy that spell?", "You may choose new targets for the copy you control", "Copy it", "Don't copy");

/// "Each [of `who`] may copy that spell and may choose new targets for the copy they control" (CR 707.10, 707.10c, 101.4): in turn order
/// from the active player, each decides, and the copy is put onto the stack with its targets before the next player decides
/// (rulings on both cards), so the last copy resolves first. How many copied it. A spell that has left the stack, countered say, is
/// copied as it last was (CR 608.2h). Curse of Echoes (each other player) and Tempt with Mayhem (each opponent) print it.
pub fn each_may_copy_the_spell(g: &mut dyn Game, source: ObjectId, spell: ObjectId, who: impl Fn(&dyn Game, PlayerId) -> bool) -> Result<u32, Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| who(g, p)).collect();
    let mut copied = 0;
    players::each_in_turn(g, &players, |g, player| {
        if effects::ask_may(g, player, source, Purpose::Ask(&COPY_THAT_SPELL))? {
            g.copy_spell(spell, player, true)?;
            copied += 1;
        }
        Ok(())
    })?;
    Ok(copied)
}

/// The delayed ability of "When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets
/// for the copy" (CR 603.7b, 707.10), for the card's `delayed` list: set up by `delayed::next_this_turn`, it triggers once on the next
/// instant or sorcery spell its controller casts this turn (the copy is not cast, CR 707.10) and ends with the turn if none is.
/// Way of the Cryomancer and Striking Palette print it.
pub const COPY_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST: AbilityDef = triggered(
    when_asked(EventMask::SPELL_CAST, crate::triggers::you_cast_instant_or_sorcery),
    copy_the_cast_spell,
    "When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.",
);

/// `COPY_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST` as printed "copy it": Rimefire Torque and Summon: G.F. Cerberus's chapter II.
pub const COPY_IT_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST: AbilityDef = triggered(
    when_asked(EventMask::SPELL_CAST, crate::triggers::you_cast_instant_or_sorcery),
    copy_the_cast_spell,
    "When you next cast an instant or sorcery spell this turn, copy it. You may choose new targets for the copy.",
);

/// "[These permanents] become copies of it [for `duration`]" (CR 707.2, 611.2c): every one of `permanents` becomes a copy of
/// `copied`, the copiable values of the object they copy, with the effect's exceptions `values` (`Game::become_copy`), as one instruction. `source` is the spell or ability doing it. The set is
/// fixed as the effect begins (CR 611.2c), each keeps its own counters and effects that are no copiable value (CR 613.1). Naga
/// Fleshcrafter's other creatures and Niko, Light of Hope's Shards print it.
pub fn become_copies(g: &mut dyn Game, source: ObjectId, permanents: &[ObjectId], copied: Copiable, values: Copiable, duration: Duration) {
    instruction(g, |g| {
        for &permanent in permanents {
            g.become_copy(source, permanent, copied, values, duration);
        }
    });
}

/// What a "you may have this creature become a copy" asks when the copy keeps the ability that made it.
pub const BECOME_A_COPY: Question =
    Question::new("Copy", "become a copy of that creature?", "It keeps this ability", "Become a copy", "Keep current form");

/// "This permanent becomes a copy of [`of`] [for `duration`], except [`exception`]" (CR 707.2, 707.9, 611.2a): the resolving ability's
/// source takes the copiable values of `of` as they are now, or as they last were if it is gone (CR 608.2h), changed by the exception,
/// which is copiable too (CR 707.9a-b). "Except it has this ability" is `.with_ability(item.ability)`: the resolving ability itself, so
/// that the copy can change again. Nothing once the source has left the battlefield. Unstable Shapeshifter and Shapeshifter's Marrow
/// print it.
pub fn this_becomes_a_copy_of(
    g: &mut dyn Game,
    item: &StackItem,
    of: ObjectId,
    exception: impl FnOnce(Copiable) -> Copiable,
    duration: Duration,
) {
    let copied = g.copiable_values(of);
    become_copies(g, item.object, &[item.object], copied, exception(copied), duration);
}

/// `this_becomes_a_copy_of` the first target: "this permanent becomes a copy of target [...]". Nothing if no target was chosen or it is
/// no longer legal (CR 608.2b). Thespian's Stage and Mirage Mirror print it.
pub fn this_becomes_a_copy_of_target(
    g: &mut dyn Game,
    item: &StackItem,
    exception: impl FnOnce(Copiable) -> Copiable,
    duration: Duration,
) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    this_becomes_a_copy_of(g, item, target, exception, duration);
    Ok(())
}

/// "You may have this permanent become a copy of [`of`]" (CR 608.2d), asking the ability's controller `question` while the permanent is
/// there to change, then `this_becomes_a_copy_of`. Whether it became the copy ("if you do"). Renegade Doppelganger and Lazav, Dimir
/// Mastermind print it.
pub fn this_may_become_a_copy_of(
    g: &mut dyn Game,
    item: &StackItem,
    of: ObjectId,
    exception: impl FnOnce(Copiable) -> Copiable,
    duration: Duration,
    question: &'static Question,
) -> Result<bool, Suspend> {
    if !crate::effects::ask_may_this_card(g, item, Purpose::Ask(question))? {
        return Ok(false);
    }
    this_becomes_a_copy_of(g, item, of, exception, duration);
    Ok(true)
}

/// `this_may_become_a_copy_of` the first target: "you may have this permanent become a copy of target [...]". Nothing is asked if the
/// target is no longer legal (CR 608.2b). Cephalid Facetaker and Crystalline Resonance print it.
pub fn this_may_become_a_copy_of_target(
    g: &mut dyn Game,
    item: &StackItem,
    exception: impl FnOnce(Copiable) -> Copiable,
    duration: Duration,
    question: &'static Question,
) -> Result<bool, Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(false) };
    this_may_become_a_copy_of(g, item, target, exception, duration, question)
}

/// "You may have this creature become a copy of target creature, except it has this ability" (CR 707.2, 707.9a, 608.2d): the copy has
/// the resolving ability, so it can change again and a copy of it has the ability too. No duration is stated, so it lasts while the
/// permanent stays on the battlefield (CR 611.2a). Artisan of Forms, Cryptoplasm and Protean Thaumaturge print it.
pub fn may_become_a_copy_that_keeps_this_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exception = |copied: Copiable| copied.with_ability(item.ability);
    this_may_become_a_copy_of_target(g, item, exception, Duration::Indefinite, &BECOME_A_COPY).map(|_| ())
}

/// "Each other [`kind`] [`whose` controls] becomes a copy of [`original`] until end of turn, except [`exception`]" (CR 707.2, 611.2c): every
/// permanent of that card type on the battlefield as this resolves but `original`, every player's with `whose` `None`. One that enters
/// or becomes one later is not affected. Mirrorweave, Naga Fleshcrafter, Nanogene Conversion and Masterful Replication print it.
pub fn each_other_becomes_a_copy(
    g: &mut dyn Game,
    item: &StackItem,
    original: ObjectId,
    kind: CardType,
    whose: Option<PlayerId>,
    exception: impl FnOnce(Copiable) -> Copiable,
) {
    let copied = g.copiable_values(original);
    let others: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != original && whose.is_none_or(|player| g.controller(id) == player) && g.chars(id).is(kind))
        .collect();
    become_copies(g, item.object, &others, copied, exception(copied), Duration::EndOfTurn);
}

/// "Target [...] becomes a copy of [a second target], except [`exception`]" (CR 707.2, 707.9b): the first target takes the second's
/// copiable values. With either target no longer legal nothing happens (CR 608.2b). Shapesharer, True Polymorph and Shuri, Wakandan
/// Inventor print it.
pub fn first_target_becomes_a_copy_of_the_second(
    g: &mut dyn Game,
    item: &StackItem,
    exception: impl FnOnce(Copiable) -> Copiable,
    duration: Duration,
) -> Result<(), Suspend> {
    let (Some(first), Some(second)) = (crate::targets::object(g, item, 0), crate::targets::object(g, item, 1)) else { return Ok(()) };
    let copied = g.copiable_values(second);
    become_copies(g, item.object, &[first], copied, exception(copied), duration);
    Ok(())
}
