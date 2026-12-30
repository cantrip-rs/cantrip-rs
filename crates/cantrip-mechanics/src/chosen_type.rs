//! "Choose a creature type" permanents (CR 205.3m, 614.12a): the type is chosen as the permanent enters and kept on it, and
//! its abilities say "of the chosen type". Banner of Kinship, Chronicle of Victory, Door of Destinies, Obelisk of Urd and Patchwork Banner print the lot.

use cantrip_api::*;

use crate::{targets, text_change};

/// "As this enters, choose a creature type" (CR 614.12a): asked of the entering permanent's controller, any creature type,
/// and kept on the permanent as `chosen_subtype`. The type chosen, if one was.
pub fn choose_creature_type(g: &mut dyn Game, entering: &mut Entering) -> Result<Option<Subtype>, Suspend> {
    choose_type_among(g, entering, Subtype::CREATURE_TYPES.to_vec())
}

/// "As this enters, choose [one of these types]" (CR 614.12a): `choose_creature_type` among `choices` only, in the order
/// given (Eclipsed Realms' eight, read through its words).
pub fn choose_type_among(g: &mut dyn Game, entering: &mut Entering, choices: Vec<Subtype>) -> Result<Option<Subtype>, Suspend> {
    let ask = RequestKind::ChooseSubtype { source: entering.object, choices, purpose: WordUse::Chosen };
    let Answer::Subtype(chosen) = g.ask(entering.controller, ask)? else { return Ok(None) };
    entering.chosen_subtype = Some(chosen);
    Ok(Some(chosen))
}

/// The eight creature types of "choose Elemental, Elf, Faerie, Giant, Goblin, Kithkin, Merfolk, or Treefolk", words of the
/// card's text (CR 612: a text-changing effect changes what is offered).
const ELEMENTAL_ELF_FAERIE_GIANT_GOBLIN_KITHKIN_MERFOLK_TREEFOLK: [Subtype; 8] =
    [Subtype::Elemental, Subtype::Elf, Subtype::Faerie, Subtype::Giant, Subtype::Goblin, Subtype::Kithkin, Subtype::Merfolk, Subtype::Treefolk];

/// "As this enters, choose Elemental, Elf, Faerie, Giant, Goblin, Kithkin, Merfolk, or Treefolk" (CR 614.12a) as a card's
/// `enters`: one of the eight, asked of its controller as it enters and kept on it (CR 607.2a). Eclipsed Realms and
/// Dawn-Blessed Pennant print it.
pub fn enters_choosing_elemental_elf_faerie_giant_goblin_kithkin_merfolk_or_treefolk(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    // The words of the text it enters with, a copy's included (CR 614.12, 400.7a).
    let words = g.words_as_enters(entering);
    let choices = ELEMENTAL_ELF_FAERIE_GIANT_GOBLIN_KITHKIN_MERFOLK_TREEFOLK.iter().map(|&t| words.subtype(t)).collect();
    choose_type_among(g, entering, choices)?;
    Ok(())
}

/// "Choose a creature type" as a spell or ability resolves (CR 608.2d): asked of `player`, any creature type, and kept
/// nowhere - the effect uses it at once. Kindred Judgment, Harmonized Crescendo, Kindred Charge and Orcrist, Goblin-cleaver ask it.
pub fn creature_type_now(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Subtype, Suspend> {
    let ask = RequestKind::ChooseSubtype { source, choices: Subtype::CREATURE_TYPES.to_vec(), purpose: WordUse::Chosen };
    // The core holds the answer to the question: one of the creature types offered (`validate`).
    let Answer::Subtype(chosen) = g.ask(player, ask)? else { unreachable!("the core answers a type choice with a type") };
    Ok(chosen)
}

/// "Choose a creature type other than Wall" as a spell or ability resolves (CR 608.2d, 205.3m): `creature_type_now` without Wall, a
/// word of `source`'s text (CR 612.2). Standardize, Imagecrafter, Mistform Mutant and Unnatural Selection print it.
pub fn creature_type_other_than_wall_now(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Subtype, Suspend> {
    let wall = g.words(source).subtype(Subtype::Wall);
    let choices = Subtype::CREATURE_TYPES.iter().copied().filter(|&t| t != wall).collect();
    text_change::one_subtype(g, player, source, choices, WordUse::Chosen)
}

/// "Choose a creature type other than Wall. Target creature becomes that type until end of turn" (CR 611.2a, 613.1d, 205.1a): the
/// type chosen replaces every creature type of the first target. Imagecrafter, Mistform Mutant and Unnatural Selection print it.
pub fn target_creature_becomes_type_other_than_wall_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let chosen = creature_type_other_than_wall_now(g, item.controller, item.object)?;
    g.add_effect(item.object, creature, EffectKind::SetCreatureType(chosen), Duration::EndOfTurn);
    Ok(())
}

/// "Choose a planeswalker type" as a spell or ability resolves (CR 608.2d, 205.3j): `creature_type_now` for the planeswalker types, every
/// one of them offered. Leori, Sparktouched Hunter asks it.
pub fn planeswalker_type_now(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Subtype, Suspend> {
    let choices = Subtype::ALL.iter().copied().filter(|t| t.card_types().has(CardType::Planeswalker)).collect();
    // The core holds the answer to the question: one of the types offered (`validate`).
    let Answer::Subtype(chosen) = g.ask(player, RequestKind::ChooseSubtype { source, choices, purpose: WordUse::Chosen })? else {
        unreachable!("the core answers a type choice with a type")
    };
    Ok(chosen)
}

/// "Creatures of the creature type of your choice get +`P`/+`T` until end of turn" (CR 608.2d, 611.2c): the type is asked of `item`'s
/// controller as the spell resolves (`creature_type_now`), then every creature on the battlefield of that type, whoever controls it,
/// gets the change as one instruction, and no creature that enters later. Tribal Unity (+X/+X, X read from the spell), Defensive
/// Maneuvers (+0/+4) and Witch's Vengeance (-3/-3) print it.
pub fn creatures_of_chosen_type_get(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) -> Result<(), Suspend> {
    let chosen = creature_type_now(g, item.controller, item.object)?;
    crate::effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).has_subtype(chosen), power, toughness);
    Ok(())
}

/// `choose_creature_type` as a card's `enters`. Chronicle of Victory, Door of Destinies, Obelisk of Urd and Patchwork Banner print exactly this.
pub fn enters_choosing_a_creature_type(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose_creature_type(g, entering)?;
    Ok(())
}

/// "Creatures you control of the chosen type" (CR 205.3m): what a static ability of the permanent affects, a creature that
/// is the chosen type, under the permanent's controller. Banner of Kinship, Chronicle of Victory, Door of Destinies, Obelisk of Urd and Patchwork Banner
/// use it as `StaticDef::affects`.
pub fn creatures_you_control_of_chosen_type(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    s.chosen_subtype(q.linked_to(source)).is_some_and(|t| so_far.is(CardType::Creature) && so_far.has_subtype(t))
        && s.obj(affected).controller == s.obj(source).controller
}

/// "Creatures of the chosen type" (CR 205.3m): as `StaticDef::affects`, every creature of the type, whoever controls it. Cover
/// of Darkness, Engineered Plague and Shared Triumph print it, Plague Engineer of the creatures its opponents control.
pub fn creatures_of_chosen_type(q: &dyn LayerQuery, source: ObjectId, _affected: ObjectId, so_far: &Chars) -> bool {
    q.state().chosen_subtype(q.linked_to(source)).is_some_and(|t| so_far.is(CardType::Creature) && so_far.has_subtype(t))
}

/// "Each other creature you control of the chosen type" (CR 205.3m): `creatures_you_control_of_chosen_type` without the permanent
/// itself, which is left out though it is the chosen type whenever it is a creature. Lifecraft Engine and Adaptive Automaton use it
/// as `StaticDef::affects`.
pub fn other_creatures_you_control_of_chosen_type(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && creatures_you_control_of_chosen_type(q, source, affected, so_far)
}

/// "... [is/are] the chosen type in addition to [its/their] other types" (CR 205.1b, 613.1d): the `modify` of a type-changing
/// static ability that adds the creature type chosen as the permanent entered and keeps the others. No type chosen (it
/// entered with its abilities lost, CR 614.12): nothing is added. Arcane Adaptation, Roaming Throne and Lifecraft Engine
/// print it.
pub fn add_chosen_type(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(chosen) = q.state().chosen_subtype(q.linked_to(source)) {
        chars.subtypes = chars.subtypes.with(chosen);
    }
}

/// "[Permanents] you control ... The same is true for [permanent] spells you control and [permanent] cards you own that aren't
/// on the battlefield" (CR 611.3a), whose object it is, of a static ability declared `.everywhere()`: a permanent on the
/// battlefield under the source's controller, a spell on the stack they control, and a card they own anywhere else that is not
/// the battlefield (a hand, a library, a graveyard, exile, the command zone, the stack under another player's control: a spell
/// is a card there, CR 112.1, 108.2). A token or a copy of a card off the battlefield is no card; a card outside the game the
/// layers leave alone (CR 400.11c). `your_creatures_spells_and_cards` and Encroaching Mycosynth ask it.
pub fn your_permanent_spell_or_card(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId) -> bool {
    let you = q.controller(source);
    let o = q.state().obj(affected);
    let your_card = o.owner == you && !o.token && !o.card_copy;
    match o.zone.kind() {
        ZoneKind::Battlefield => q.controller(affected) == you,
        ZoneKind::Stack => q.controller(affected) == you || your_card,
        _ => your_card,
    }
}

/// "Creatures you control ... The same is true for creature spells you control and creature cards you own that aren't on
/// the battlefield" (CR 611.3a, 613.1d): the `affects` of a static ability declared `.everywhere()`, judged on what the layers
/// before made the object - a creature that is `your_permanent_spell_or_card`. Arcane Adaptation, Conspiracy
/// and Maskwood Nexus print it; Rukarumel, Biologist does off the battlefield, with a clause of its own on it.
pub fn your_creatures_spells_and_cards(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && your_permanent_spell_or_card(q, source, affected)
}

/// "Whenever you cast a spell of the chosen type" (CR 603.2): the spell's own subtypes on the stack (CR 205.3), the type
/// chosen for the ability that asks (`Query::linked_to`). Chronicle of Victory and Door of Destinies print it, asked with its
/// controller (`when_asked`). The spell is the trigger's subject ("that spell"), which Reflections of Littjara copies.
pub fn you_cast_chosen_type(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == asker.controller => {
            let chosen = q.state().chosen_subtype(q.linked_to(asker))?;
            if q.chars(*spell).has_subtype(chosen) { Fired::about(Target::Object(*spell)) } else { None }
        }
        _ => None,
    }
}
