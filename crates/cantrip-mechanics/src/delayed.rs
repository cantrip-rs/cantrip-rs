//! "At the beginning of the next end step, [do something] to it" (CR 603.7): a delayed triggered ability a spell or ability
//! sets up about one object. The card lists the ability in its `delayed`; these register it and are the bodies it names.

use cantrip_api::*;

/// The card whose `delayed` list the resolving ability's delayed ability is in: the card the ability being resolved belongs to
/// (`item.ability`). That is the source's card for its own ability, the card it copies for a copy (CR 707.2), and the card that
/// granted it for an ability the source has been given (CR 113.6, 613.1f: Agatha's Soul Cauldron lending an exiled creature's
/// ability, Way of the Cryomancer's planeswalkers), whatever the source is.
fn ability_card(_: &dyn Game, item: &StackItem) -> CardId {
    item.ability.card
}

/// Sets up the card's delayed ability number `ability` (an index into its `delayed` list) to trigger at the beginning of
/// the next end step (CR 603.7), about `subject`, controlled by the resolving ability's controller. Sneak Attack, Through
/// the Breach and Flickerwisp use it. An ability about what a permanent became as it left the battlefield carries every card
/// of a merged one (CR 731.3c), with `at_next_end_step_about`. The ability is the resolving ability's card: the card it
/// copies, for a copy (Phantasmal Image as Flickerwisp, CR 707.2).
pub fn at_next_end_step(g: &mut dyn Game, item: &StackItem, ability: u8, subject: Target) {
    let this = ability_card(g, item);
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::End, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(this, ability),
        subject,
    );
}

/// "At the beginning of your next upkeep, pay [cost]. If you don't, you lose the game" as a resolving spell's last sentence (CR
/// 603.7): sets up the card's delayed ability 0, which is `pay_or_lose_the_game`, for the first upkeep of its controller's turn
/// that has not begun yet - the next turn's, when it resolves during that player's own upkeep (CR 503.1). The ability is the card
/// the resolving spell is, so a copy owes its own payment, controlled by the copy's controller (CR 707.10, 603.7d). Pact of
/// Negation, Intervention Pact and Summoner's Pact print it.
pub fn at_your_next_upkeep(g: &mut dyn Game, item: &StackItem) {
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(item.controller) },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::None,
    );
}

/// "Pay [`cost`]. If you don't, you lose the game." (CR 118.12, 104.3e): the ability's controller may pay as it resolves, making
/// mana while asked (CR 605.3a); one who declines, or cannot pay, loses. Passing never answers it. The Pacts print it.
pub fn pay_or_lose_the_game(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost}?", "If you don't, you lose the game", "Pay {cost}", "Don't pay").no_default();
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost, &QUESTION)? {
        g.lose_game(item.controller);
    }
    Ok(())
}

/// "Draw a card at the beginning of the next turn's upkeep" (CR 603.7): sets up the card's delayed ability 0, the draw, to trigger
/// at the beginning of the next turn's upkeep, whoever's turn it is, under the resolving ability's controller. Pyknite and
/// Carrier Pigeons print it as they enter.
pub fn draw_at_next_turns_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.delayed_trigger(
        DelayedWhen::StepOfNextTurn { step: Step::Upkeep, of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::None,
    );
    Ok(())
}

/// Sets up the card's delayed ability number `ability` to trigger at the beginning of the end of combat step (CR 513.1, 603.7),
/// about `subject`, controlled by the resolving ability's controller. Cockatrice and Abomination ("destroy that creature at end of
/// combat") use it, with `DESTROY_THAT_CREATURE_AT_END_OF_COMBAT`.
pub fn at_end_of_combat(g: &mut dyn Game, item: &StackItem, ability: u8, subject: Target) {
    let this = ability_card(g, item);
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::EndOfCombat, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(this, ability),
        subject,
    );
}

/// `at_end_of_combat` about each of `created`, the tokens the resolving ability has just made: "Exile that token at end of combat",
/// "Sacrifice that token at end of combat" (CR 603.7, 603.7c), with `exile_subject` or `sacrifice_created` as the card's delayed
/// ability number `ability`. Nothing is set up when no token was made. Geist of Saint Traft, Kari Zev, Skyship Raider, Gemini
/// Engine, Kavaron Harrier, Mirror-Style Master and U.S.S. Stargazer print it.
pub fn at_end_of_combat_about(g: &mut dyn Game, item: &StackItem, ability: u8, created: &[ObjectId]) {
    if created.is_empty() {
        return;
    }
    let this = ability_card(g, item);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::EndOfCombat, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(this, ability),
        created,
    );
}

/// "At end of combat, ..." about this object (CR 603.7, 603.7c): the trigger's effect, setting up the card's delayed ability number 0
/// about the permanent whose ability triggered, so the delayed ability can tell it is still the same object. Time Elemental and
/// Fortune, Loyal Steed use it.
pub fn at_end_of_combat_about_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    at_end_of_combat(g, item, 0, Target::Object(item.object));
    Ok(())
}

/// "Destroy that creature at end of combat" (CR 603.7c): the trigger's effect, setting up `DESTROY_THAT_CREATURE_AT_END_OF_COMBAT`
/// (the card's delayed ability number 0) about the creature the trigger is about.
pub fn destroy_that_creature_at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    at_end_of_combat(g, item, 0, item.subject);
    Ok(())
}

/// The delayed ability of "destroy that creature at end of combat" (CR 603.7c), the body of `effects::destroy_subject`; a card lists it
/// among its `delayed` abilities and names its index in `at_end_of_combat`.
pub const DESTROY_THAT_CREATURE_AT_END_OF_COMBAT: AbilityDef = destroy_that_at_end_of_combat("Destroy that creature at end of combat.");

/// The same delayed ability with a card's own wording of it, for a card whose text names the object another way ("destroy that Wall
/// at end of combat": Battering Ram), so the ability's text is the card's Oracle text.
pub const fn destroy_that_at_end_of_combat(text: &'static str) -> AbilityDef {
    delayed_trigger(crate::effects::destroy_subject, text)
}

/// "Exile [the target in slot `slot`]. Return that card to the battlefield under its owner's control at the beginning of the next
/// end step" (CR 603.7): exiles the target and sets up the card's delayed ability number `ability` about the card exiled, but only
/// if it is in exile: a token ceases to exist (CR 111.7, 400.7), and an exile replaced to somewhere else leaves nothing to
/// return. Nothing at all happens if the target is no longer a legal target as the ability resolves, or none was chosen ("up to
/// one"). Flickerwisp, Ennis, Debate Moderator, S.H.I.E.L.D. Flying Car and Wiccan, Rising Magician print it.
pub fn exile_target_then_return_at_next_end_step(g: &mut dyn Game, item: &StackItem, slot: usize, ability: u8) {
    let Some(object) = crate::targets::object(g, item, slot) else { return };
    // Every card a merged permanent became is returned (CR 731.3c): the delayed ability carries them all
    // (`return_subject_to_battlefield`). It is created whatever was exiled (CR 603.7a), a token too, which will have ceased to
    // exist by then (CR 111.7), so the ability does nothing as it resolves (CR 603.7c).
    let exiled: Vec<ObjectId> = g.exile_all(&[object]).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    match exiled[..] {
        [] => {}
        [one] => at_next_end_step(g, item, ability, Target::Object(one)),
        _ => at_next_end_step_about(g, item, ability, &exiled),
    }
}

/// `exile_target_then_return_at_next_end_step` as the body of a trigger or spell whose one target is its slot 0 and whose
/// delayed ability is the card's number 0: Balance of Terror, Chief Kyle, Transporter Tech, Conciliator's Duelist, Ennis,
/// Debate Moderator, Ghost of Illyria, S.H.I.E.L.D. Flying Car, Test of Priorities and Wiccan, Rising Magician print it.
pub fn exile_target_then_return_at_next_end_step_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target_then_return_at_next_end_step(g, item, 0, 0);
    Ok(())
}

/// "Exile this [permanent]. Return it to the battlefield under its owner's control at the beginning of the next end step" (CR
/// 701.13, 603.7): the card's delayed ability number 0 (`return_exiled_to_battlefield`) is set up as this resolves whether or not
/// anything was exiled (CR 603.7a), about the object exiled (CR 603.7c). If this had left the battlefield already - sacrificed for
/// the ability's own cost, say - nothing is exiled and nothing returns (CR 400.7). Aetherling, Anurid Brushhopper, Fleeting Spirit
/// and Ghost Council of Orzhova print it.
pub fn exile_this_then_return_at_next_end_step_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&[item.object]);
    at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

/// "Exile those targets. Return those cards to the battlefield under their owner's control at the beginning of the next end
/// step." (CR 603.7, 400.7): the targets still legal as the spell resolves are exiled together, and the card's delayed ability
/// number 0 is set up about the cards exiled - a token has ceased to exist and does not return, and a card that left exile in
/// between is a new object and does not either. Elrond, Moon-Reader prints it of up to two other nonland permanents and
/// Temporal Tribulation of two permanents.
pub fn exile_targets_then_return_at_next_end_step_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&crate::targets::legal_objects(g, item));
    at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

/// Sets up the card's delayed ability number 0 to trigger "this turn" (CR 603.7b): each time its `listens`/`matches`
/// accept an event, until the turn ends, controlled by the resolving ability's controller. `watched` is the object the
/// ability's `matches` is asked of: the spell or ability's own source (`item.object`) for "whenever a creature you control
/// dies this turn", the creature it is about for "when it dies this turn". Whichever it is, the delayed ability's source is
/// the spell, or the source of the ability, that made it (CR 603.7d-e), never the object it watches: one watching another
/// object is `this_turn_watching`, so what its source is - its types, its colors, whether it is a permanent - is judged
/// of that spell or source (Echo, Perceptive Prodigy's "from a creature source", protection). A `matches` that says "you"
/// is written `when_asked`: the ability's controller it is told is this resolving ability's controller (CR 603.7d-e),
/// whoever controls `watched` later. An ability whose effect reads "that creature" as its subject calls `this_turn_watching`
/// itself, since the creature may be its own source (Okoye's target). Forth Eorlingas!, Glimpse of Nature, Rite of Harmony, Showdown of the Skalds, Thunder
/// of Unity, Warhost's Frenzy and Captain Howler use it. The ability is the card's as the resolving ability has it,
/// the card it copies for a copy.
pub fn this_turn(g: &mut dyn Game, item: &StackItem, watched: ObjectId) {
    if watched != item.object {
        return this_turn_watching(g, item, watched);
    }
    let this = ability_card(g, item);
    g.delayed_trigger(DelayedWhen::ThisTurn, item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
}

/// Sets up the card's delayed ability number `ability` to trigger "until the end of your next turn, whenever [event]"
/// (CR 603.7b, 611.2a): each time its `listens`/`matches` accept an event, for the rest of this turn and all of its
/// controller's next turn (`DelayedWhen::ThroughNextTurnOf`), controlled by the resolving ability's controller. `source` is the
/// object its `matches` is asked of, as for `this_turn`. Season of the Bold prints it.
pub fn through_your_next_turn(g: &mut dyn Game, item: &StackItem, ability: u8, source: ObjectId) {
    let card = ability_card(g, item);
    let after = g.state().turn.number;
    g.delayed_trigger(DelayedWhen::ThroughNextTurnOf { player: item.controller, after }, source, item.controller, AbilityRef::delayed(card, ability), Target::None);
}

/// Watch a particular object for events this turn while keeping the creating spell or ability as the source
/// (CR 603.7b, 603.7d-e). A Good Day to Die and End-Blaze Epiphany both watch a creature dying this turn.
/// The trigger receives its event's `Fired` payload; when it supplies no subject, the watched object is the subject
/// (`item.subject`, what the ability's effect reads for "that creature": `item.object` is its source). Its `condition`
/// is asked of that source, so an intervening "if" about the watched object is asked in its `matches` and again as it
/// resolves (Stolen Uniform, CR 603.4). The captured words belong to the creating ability.
pub fn this_turn_watching(g: &mut dyn Game, item: &StackItem, watched: ObjectId) {
    let card = ability_card(g, item);
    g.delayed_trigger(DelayedWhen::WatchingThisTurn, item.object, item.controller, AbilityRef::delayed(card, 0), Target::Object(watched));
}

/// "Choose target creature. When that creature dies this turn, ..." (CR 603.7a-c): `this_turn_watching` about the target in slot 0
/// as an ability's whole effect. Nothing if it is no longer a legal target (CR 608.2b). Reincarnation and
/// Cryptek (it dies) and Paladin of Prahv (it deals damage) print it.
pub fn this_turn_watching_target_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(watched) = crate::targets::object(g, item, 0) else { return Ok(()) };
    this_turn_watching(g, item, watched);
    Ok(())
}

/// "Whenever a creature you control enters this turn, put a +1/+1 counter on it and it gains haste until end of turn" (CR 603.7b,
/// 611.2): the body of that delayed ability, listed in the card's `delayed` on `CREATURE_YOU_CONTROL_ENTERS`. The creature that
/// entered is the trigger's subject (CR 603.6a, 608.2h), not a batch of `event_objects`, which a trigger that is not "one or more"
/// does not carry. The Naked Time and First Day of Class print it.
pub fn counter_and_haste_on_entered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    instruction(g, |g| {
        g.add_counters(creature, CounterKind::PlusOne, 1);
        crate::haste_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

/// Sets up the card's delayed ability number `ability` to trigger "until your next turn, whenever [that object] [event]"
/// (CR 603.7b-e, 611.2a): each time its `listens`/`matches` accept an event of `watched`, from now until the resolving
/// ability's controller's next turn begins, through every other player's turn (`DelayedWhen::WatchingUntilNextTurnOf`).
/// Its source is the spell, or the source of the ability, that made it, and its controller that ability's controller (CR
/// 603.7d-e): "you" is that player whoever controls `watched`, and it goes on working after its source has left the
/// battlefield (Tamiyo, Field Researcher's ruling). It watches that object alone (CR 400.7): the same one after a change
/// of control, never what it becomes after leaving the battlefield. Its trigger is about `watched` (`item.subject`) unless
/// its event names something else. One for each object it watches, so two of them dealing combat damage at once are two
/// triggers (Tamiyo's ruling). Tamiyo, Field Researcher and Kang Dynasty print it. The ability is the card's as the
/// resolving ability has it, the card it copies for a copy.
pub fn until_your_next_turn_watching(g: &mut dyn Game, item: &StackItem, ability: u8, watched: ObjectId) {
    let card = ability_card(g, item);
    g.delayed_trigger(DelayedWhen::WatchingUntilNextTurnOf(item.controller), item.object, item.controller, AbilityRef::delayed(card, ability), Target::Object(watched));
}

/// "Target creature gets +`P`/+`T` until end of turn. When that creature leaves the battlefield this turn, sacrifice this creature."
/// (CR 611.2a, 603.7c): the pump, its sentence ended, then the delayed ability 0 watching that creature (`triggers::THIS_LEAVES`
/// into `effects::sacrifice_self`). Nothing if the target is no longer legal. Kjeldoran Elite Guard (+2/+2) and Kjeldoran Guard
/// (+1/+1) print it.
pub fn target_creature_gets_then_sacrifice_this_when_it_leaves<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(watched) = crate::targets::object(g, item, 0) else { return Ok(()) };
    crate::effects::target_creature_gets::<P, T>(g, item)?;
    g.end_sentence();
    this_turn_watching(g, item, watched);
    Ok(())
}

/// Sets up the card's delayed ability number `ability` to trigger "when you next [event] this turn" (CR 603.7b): once, the
/// first time its `listens`/`matches` accept an event this turn, controlled by the resolving ability's controller; it ends
/// with the turn if it never does. `source` is the object its `matches` is asked of, as for `this_turn`. Each call is a
/// separate ability, so two activations both trigger on the same next event. The ability is the resolving ability's card
/// (the card it copies, for a copy). Loki Laufeyson uses it; Doublecast, Teach by Example and Galvanic Iteration print it.
pub fn next_this_turn(g: &mut dyn Game, item: &StackItem, ability: u8, source: ObjectId) {
    let card = ability_card(g, item);
    g.delayed_trigger(DelayedWhen::NextThisTurn, source, item.controller, AbilityRef::delayed(card, ability), Target::None);
}

/// `next_this_turn` for an ability about a number settled as the spell or ability that sets it up resolves (CR 603.7, 608.2h): the
/// delayed ability carries `number` (`StackItem::chosen`). Sea Gate Stormcaller (once, or twice if kicked) and Storm King's Thunder (X)
/// set one up for `copy::copy_the_cast_spell_times_carried`.
pub fn watch_for_the_next_carrying(g: &mut dyn Game, item: &StackItem, ability: u8, number: u32) {
    let card = ability_card(g, item);
    let ability = AbilityRef::delayed(card, ability);
    g.delayed_trigger_carrying(DelayedWhen::NextThisTurn, item.object, item.controller, ability, Target::None, ChosenValue::Number(number));
}

/// "Choose target creature. At this turn's next end of combat, ..." (CR 603.7, 608.2): the whole effect of a spell that sets up the
/// card's delayed ability number 0 for this turn's next end of combat (`triggers::END_OF_COMBAT`, `DelayedWhen::NextThisTurn`), about
/// its first target. Nothing if the target is no longer legal. Glyph of Doom and Venomous Breath print it.
pub fn about_target_at_this_turns_next_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let card = ability_card(g, item);
    g.delayed_trigger_about(DelayedWhen::NextThisTurn, item.object, item.controller, AbilityRef::delayed(card, 0), &[object]);
    Ok(())
}

/// The whole effect of "When you next [event] this turn, ..." (CR 603.7b) for a spell or ability that does nothing else: it sets up
/// the card's delayed ability number ABILITY (`next_this_turn`), for an effect function of a `spell`, `ability`, loyalty or chapter.
/// Flamehold Grappler, Pit Automaton, Rimefire Torque, Pigment Wrangler's Striking Palette, Loki Laufeyson, Summon: Brynhildr,
/// Summon: G.F. Cerberus's chapter II and Teach by Example print it with number 0; Summon: G.F. Cerberus's chapter III, Way of the
/// Cryomancer's [-3] and The Clone Saga's chapter II with number 1.
pub fn watch_for_the_next<const ABILITY: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    next_this_turn(g, item, ABILITY, item.object);
    Ok(())
}

/// "Put target creature card from a graveyard onto the battlefield under your control. It gains haste. Exile it at the beginning of
/// the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else." (CR 603.7c, 614.1a, 400.7): the
/// delayed exile (the card's delayed ability 0, `exile_subject`) and the replacement belong to the effect, not to abilities of the
/// creature, and end with that object. The target gone (CR 608.2b), or the card not on the battlefield afterwards, nothing more
/// happens. Whip of Erebos, Gruesome Encore and Moira and
/// Teshar print it.
pub fn return_first_target_with_haste_until_the_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if !g.is_on_battlefield(returned) {
        return Ok(());
    }
    crate::effects::gain_haste(g, item.object, returned);
    g.exile_on_leave(returned);
    at_next_end_step(g, item, 0, Target::Object(returned));
    Ok(())
}

/// `at_next_end_step_about` for "at the beginning of your next end step" (CR 603.7): the first end step of the ability's
/// controller's turn that has not begun yet, which is this turn's when the ability resolves before it. Dragonhawk, Fate's
/// Tempest uses it for the cards it exiled.
pub fn at_your_next_end_step_about(g: &mut dyn Game, item: &StackItem, ability: u8, created: &[ObjectId]) {
    let card = ability_card(g, item);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::End, on_turn_of: Some(item.controller) },
        item.object,
        item.controller,
        AbilityRef::delayed(card, ability),
        created,
    );
}

/// Sets up the card's delayed ability number `ability` to trigger at the beginning of the next end step (CR 603.7), carrying
/// the objects `created` (CR 603.7c) to the moment it triggers, where `event_objects` of its stack item gives them back.
/// The ability is the card as the resolving ability has it: its card, or the card it copies or was granted by. Mobilize's Warriors and Dalkovan Encampment's
/// use it with `sacrifice_created`.
pub fn at_next_end_step_about(g: &mut dyn Game, item: &StackItem, ability: u8, created: &[ObjectId]) {
    let card = ability_card(g, item);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::End, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(card, ability),
        created,
    );
}

/// "... at the beginning of the next end step" (CR 603.7) from a dies ability: sets up the card's delayed ability number `ABILITY`
/// about the cards the dying permanent became in the graveyard, every card of it if it was a merged permanent (CR 731.3c, 603.7c). A
/// token has ceased to exist by then (CR 111.7) and finds nothing, so nothing is set up. Leaving the graveyard before then makes
/// it a different object (CR 400.7). The dying permanent is the ability's source for a permanent's own "when this dies"
/// (Nine-Lives Familiar), and the object a delayed "when it dies this turn" watches, its subject, for one (Dr. Leonard "Bones"
/// McCoy: its source is McCoy, CR 603.7e).
pub fn at_next_end_step_about_what_it_became<const ABILITY: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = item.subject.object().unwrap_or(item.object);
    let cards = g.found_all_after_move(died);
    if !cards.is_empty() {
        at_next_end_step_about(g, item, ABILITY, &cards);
    }
    Ok(())
}

/// "Return it to the battlefield under its owner's control at the beginning of the next end step and you skip your next draw step" (CR
/// 603.7, 614.10) from a dies ability: sets up the card's delayed ability number 0, `RETURN_IT_TO_THE_BATTLEFIELD`, about what the
/// creature became, and has the ability's controller skip the draw step now, whatever becomes of the card (the ruling). Molten
/// Firebird and Ivory Gargoyle print it.
pub fn return_it_at_next_end_step_and_skip_next_draw_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    at_next_end_step_about_what_it_became::<0>(g, item)?;
    g.skip_next(item, item.controller, SkippedPart::DrawStep);
    Ok(())
}

/// The delayed ability of "return it to the battlefield under its owner's control at the beginning of the next end step" (CR 603.7c),
/// the body of `return_subject_to_battlefield`.
pub const RETURN_IT_TO_THE_BATTLEFIELD: AbilityDef =
    delayed_trigger(return_subject_to_battlefield, "Return it to the battlefield under its owner's control at the beginning of the next end step.");

/// `at_next_end_step_about` for "at the beginning of the next upkeep" (CR 503.1, 603.7): the next upkeep step to begin,
/// whoever's turn it is in, carrying the objects `created` (CR 603.7c). Firion, Wild Rose Warrior sacrifices its token then
/// (`sacrifice_created`); The Eagles Are Coming! carries the creatures it returned.
pub fn at_next_upkeep_about(g: &mut dyn Game, item: &StackItem, ability: u8, created: &[ObjectId]) {
    let card = ability_card(g, item);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(card, ability),
        created,
    );
}

/// `at_next_upkeep_about` for "at the beginning of your next upkeep" (CR 503.1, 603.7): the first upkeep step to begin in a turn of
/// the ability's controller, whoever else's come before it. Rescue from the Underworld and Vanish into Memory return a card then.
pub fn at_your_next_upkeep_about(g: &mut dyn Game, item: &StackItem, ability: u8, created: &[ObjectId]) {
    let card = ability_card(g, item);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(item.controller) },
        item.object,
        item.controller,
        AbilityRef::delayed(card, ability),
        created,
    );
}

/// "Return it [that card] to its owner's hand at the beginning of the next end step" (CR 603.7c, 400.3): the carried cards
/// (`at_next_end_step_about_what_it_became`) or permanents (`at_next_end_step_about`) that are still where they were. One that left
/// first is a new object and stays where it went (CR 400.7). The Scarab God and Liesa, Forgotten Archangel print it of a card, Ilharg,
/// the Raze-Boar of a creature.
pub fn return_carried_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let carried = g.event_objects(item).to_vec();
    g.return_to_hand(&carried);
    Ok(())
}

/// "Destroy it at the beginning of the next end step": destroy the carried objects that are still
/// permanents (CR 603.7c, 400.7, 701.8). Glyph of Destruction and Old Hob, Alleycat Blues use it.
pub fn destroy_carried(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = g.event_objects(item).to_vec();
    g.destroy_all(&objects);
    Ok(())
}

/// "Sacrifice them": the objects the delayed ability carries (`at_next_end_step_about`) that are still on the battlefield
/// as the objects they were (CR 603.7c, 400.7), sacrificed in one action by this ability's controller (CR 603.7d-e), who
/// can't sacrifice one another player controls now (CR 701.21a).
pub fn sacrifice_created(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let created = g.event_objects(item).to_vec();
    g.sacrifice(item.controller, &created);
    Ok(())
}

/// The delayed ability of "sacrifice them at the beginning of the next end step" (CR 603.7c), the body of
/// `sacrifice_created`; a card lists it among its `delayed` abilities and names its index in `at_next_end_step_about`.
pub const SACRIFICE_CREATED: AbilityDef = delayed_trigger(sacrifice_created, "Sacrifice them at the beginning of the next end step.");

/// "Sacrifice it": the delayed ability's subject, if it is still the object it was on the battlefield (CR 603.7c, 400.7)
/// and this ability's controller (CR 603.7d-e) still controls it (CR 701.21a). Sneak Attack and Through the Breach print it
/// at the next end step.
pub fn sacrifice_subject(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.sacrifice(item.controller, &[it]);
    }
    Ok(())
}

/// "Exile it": the delayed ability's subject, if it is still the object it was on the battlefield (CR 603.7c, 400.7).
/// Shallow Grave, Goryo's Vengeance and Corpse Dance print it at the next end step. A delayed ability that carries several
/// objects (`at_next_end_step_about`: Vindictive Triumph, whose "it" is each card of a merged permanent it returned, CR 731.3c)
/// exiles each that is still the object it was on the battlefield, together.
pub fn exile_subject(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.subject == Target::None {
        let carried: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&c| is_live(g, c) && g.is_on_battlefield(c)).collect();
        g.exile_all(&carried);
        return Ok(());
    }
    if let Target::Object(it) = item.subject
        && is_live(g, it)
        && g.is_on_battlefield(it)
    {
        g.exile(it);
    }
    Ok(())
}

/// "Return that card to the battlefield under its owner's control": the delayed ability's subject, or the cards a merged
/// permanent became, which it carries (CR 731.3c, `at_next_end_step_about`), each if it is still the card it was when the
/// ability was set up (a new object if it has left the exile or graveyard it was in, CR 603.7c, 400.7), all together (CR
/// 101.4). Flickerwisp (from exile) and The Guardian of Forever (from the graveyard) print it at the next end step.
pub fn return_subject_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = match item.subject {
        Target::Object(card) => vec![card],
        _ => g.event_objects(item).to_vec(),
    };
    let entering: Vec<(ObjectId, PlayerId)> = cards.into_iter().filter(|&c| is_live(g, c)).map(|c| (c, g.obj(c).owner)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

/// "Return those cards to the battlefield under their owners' control": the cards the delayed ability carries
/// (`at_next_end_step_about`) that are still the cards they were and still in exile (CR 603.7c, 400.7: one that left exile is a
/// new object, a token has ceased to exist, CR 111.7), put onto the battlefield together (CR 101.4), each under its owner's
/// control (CR 110.2a). Yorion, Sky Nomad and Hide on the Ceiling print it at the next end step.
pub fn return_exiled_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = crate::library::still_exiled(g, g.event_objects(item));
    let entering: Vec<(ObjectId, PlayerId)> = cards.into_iter().map(|c| (c, g.obj(c).owner)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

/// "Return those cards to the battlefield tapped under their owners' control at the beginning of the next end step" (CR 603.7,
/// 110.2a): the cards the delayed ability carries that are still the cards they were and still in exile (CR 603.7c, 400.7; a
/// token has ceased to exist, CR 111.7) enter together (CR 101.4), tapped, each under its owner's control. Morningtide's Light,
/// Disorder in the Court and Golden Argosy print it.
pub fn return_exiled_tapped_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = crate::library::still_exiled(g, g.event_objects(item));
    let entering: Vec<(ObjectId, PlayerId, bool)> = cards.into_iter().map(|c| (c, g.obj(c).owner, true)).collect();
    g.put_all_onto_battlefield_as(&entering)?;
    Ok(())
}

/// "Return it to the battlefield under its owner's control with a [counter] on it": the card the delayed ability set up by
/// `exile_target_then_return_at_next_end_step` is about, or each card a merged permanent became (CR 731.3c), if still the card
/// it was and still in exile (CR 603.7c, 400.7; a token has ceased to exist, CR 111.7), put onto the battlefield together
/// (CR 101.4), each under its owner's control and entering with `counters` (CR 122.6). Parting Gust (a +1/+1 counter) and
/// Salvation Swan (a flying counter) print it.
pub fn return_exiled_with_counters(g: &mut dyn Game, item: &StackItem, counters: &[(CounterKind, i32)]) -> Result<(), Suspend> {
    let cards = match item.subject {
        Target::Object(card) => vec![card],
        _ => g.event_objects(item).to_vec(),
    };
    let entering: Vec<(ObjectId, PlayerId, bool)> = crate::library::still_exiled(g, &cards).into_iter().map(|c| (c, g.obj(c).owner, false)).collect();
    g.put_all_onto_battlefield_with_counters(&entering, counters)?;
    Ok(())
}

/// "Return that card to the battlefield under its owner's control with a +1/+1 counter on it": `return_exiled_with_counters` with the
/// one counter. Parting Gust, Long Road Home and Otherworldly Journey print it.
pub fn return_exiled_with_a_plus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    return_exiled_with_counters(g, item, &[(CounterKind::PlusOne, 1)])
}

/// "Return [those cards] to the battlefield under your control": the cards the delayed ability carries, in whatever zone it was set
/// up about them in, each if it is still the card it was (a new object once it has left that zone, CR 603.7c, 400.7), onto the
/// battlefield together under this ability's controller, who need not be its owner (CR 101.4, 110.2a). Avacyn, Angel of Horror and
/// Rescue from the Underworld print it.
pub fn return_carried_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = g.event_objects(item).iter().copied().filter(|&card| is_live(g, card)).map(|card| (card, item.controller)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

/// "Return it to the battlefield transformed under [its owner's / your] control at the beginning of the next end step" (CR 712.11a,
/// 110.2a, 603.7c): the cards the delayed ability carries (`at_next_end_step_about_what_it_became`), each if it is still the card it
/// was, with its back face up, under its owner's control when `OWNERS` and otherwise under this ability's controller's. A card with
/// no back face stays where it is (CR 712.11a). Biolume Egg (its owner's) and Loyal Cathar (yours) print it.
pub fn return_carried_transformed<const OWNERS: bool>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&card| is_live(g, card)).collect();
    for card in cards {
        let controller = if OWNERS { g.obj(card).owner } else { item.controller };
        g.put_onto_battlefield_transformed(card, controller, false)?;
    }
    Ok(())
}

/// "Return it to your hand": the delayed ability's subject, if it is still the object it was on the battlefield (CR 603.7c,
/// 400.7); it goes to its owner's hand (CR 400.3), and `return_to_hand` leaves an object that has changed zones alone.
/// Anzrag's Rampage prints it at the next end step. As "return it to its owner's hand" of any trigger's subject, Cowardice prints
/// it of a creature that became a target and Dissipation Field of a permanent that dealt damage.
pub fn return_subject_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.return_to_hand(&[it]);
    }
    Ok(())
}

/// "Take an extra turn after this one. At the beginning of that turn's end step, you lose the game." (CR 500.7, 603.7): the
/// extra turn is the resolving spell's controller's, and the delayed ability (the card's `delayed` number `ability`,
/// `LOSE_AT_THAT_END_STEP`) waits for that turn's end step alone. If that turn is skipped (CR 500.11; Final Fortune's ruling:
/// "If you end up skipping the extra turn that is gained, you do not lose the game") or ends without an end step (Sundial of
/// the Infinite, CR 603.7, 725.1e), it never triggers. Final Fortune, Last Chance and Chance for
/// Glory print it.
pub fn extra_turn_then_lose(g: &mut dyn Game, item: &StackItem, ability: u8) {
    if let Some(turn) = g.add_extra_turn(item.controller) {
        lose_at_that_end_step(g, item, turn, ability);
    }
}

/// The second sentence of `extra_turn_then_lose` alone, about the extra turn `turn` a card has given: Alchemist's Gambit says
/// more of that turn, and loses this sentence when cleaved.
pub fn lose_at_that_end_step(g: &mut dyn Game, item: &StackItem, turn: u32, ability: u8) {
    let card = ability_card(g, item);
    g.delayed_trigger(
        DelayedWhen::ExtraTurnStep { step: Step::End, turn },
        item.object,
        item.controller,
        AbilityRef::delayed(card, ability),
        Target::None,
    );
}

/// The delayed ability `lose_at_that_end_step` sets up; a card lists it among its `delayed` abilities.
pub const LOSE_AT_THAT_END_STEP: AbilityDef = delayed_trigger(crate::effects::you_lose_the_game, "At the beginning of that turn's end step, you lose the game.");

/// `at_next_end_step_about` for "at the beginning of the [step] on your next turn" (CR 603.7): that step of the ability's
/// controller's first turn to begin after this one, never this turn's, even when this turn is theirs. If that turn ends
/// without the step, the ability never triggers (`DelayedWhen::NextTurnStep`). Kav Landseeker prints it for the end step,
/// Meandering Towershell for the declare attackers step.
pub fn at_step_on_your_next_turn_about(g: &mut dyn Game, item: &StackItem, step: Step, ability: u8, created: &[ObjectId]) {
    let card = ability_card(g, item);
    let after = g.state().turn.number;
    g.delayed_trigger_about(
        DelayedWhen::NextTurnStep { step, player: item.controller, after },
        item.object,
        item.controller,
        AbilityRef::delayed(card, ability),
        created,
    );
}

/// Sets up the card's delayed ability number `ability` to trigger "at the beginning of your next main phase" (CR 603.7), about
/// `subject`, controlled by the resolving ability's controller. Which step that is depends on when this resolves: from the
/// controller's own precombat main phase or combat it is that turn's postcombat main phase, from anywhere else the
/// precombat main phase of their next turn (this turn's, before it has begun). Mana Drain and Mana Sculpt use it.
pub fn at_your_next_main_phase(g: &mut dyn Game, item: &StackItem, ability: u8, subject: Target) {
    let turn = g.state().turn;
    let step = if turn.active == item.controller
        && (Step::PrecombatMain as u8..Step::PostcombatMain as u8).contains(&(turn.step() as u8))
    {
        Step::PostcombatMain
    } else {
        Step::PrecombatMain
    };
    let this = ability_card(g, item);
    g.delayed_trigger(
        DelayedWhen::Step { step, on_turn_of: Some(item.controller) },
        item.object,
        item.controller,
        AbilityRef::delayed(this, ability),
        subject,
    );
}

/// "Target creature gets +`P`/+0 until end of turn. When it dies this turn, [do something]" (CR 611.2a, 603.7c): the creature in
/// target slot 0 gets +`P`/+0 and the card's delayed ability number 0 is set up fixed on that very object, so it triggers only
/// when it dies (a creature that left and came back is a new object, CR 400.7); its source is this spell or ability's source
/// (CR 603.7d-e). A target no longer legal as this resolves does nothing and sets up nothing (CR 608.2b). A Good Day to Die,
/// Grim Javelineer and Turn Inside Out print it.
pub fn target_creature_gets_plus_power_and_a_delayed_ability_for_when_it_dies<const P: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    crate::pump(g, item.object, creature, P, 0);
    this_turn_watching(g, item, creature);
    Ok(())
}

/// "Until end of turn, target creature gains '[a triggered ability]'" (CR 611.2a, 613.1f): the creature in target slot 0 gets the card's
/// delayed ability number 0 as an ability of its own (so its controller controls the triggers) until the cleanup step, fixed to the
/// creature as this resolves (CR 611.2c). The target gone nothing is gained (CR 608.2b). Undying Malice, Not Dead After All, Rhys the
/// Evermore (persist) and Fire Nation Palace (firebending 4) print it.
pub fn first_target_gains_its_delayed_ability_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let this = ability_card(g, item);
    g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
    Ok(())
}

/// "Until end of turn, any number of target creatures each gain '[an ability]'" (CR 611.2a, 611.2c, 613.1f): every target still legal
/// as this resolves (CR 608.2b) gets the card's delayed ability number 0 as an ability of its own until the cleanup step, so its own
/// controller activates it or controls its triggers. One instruction. Launch the Fleet prints it, and Setessan Tactics after its +1/+1.
pub fn each_target_gains_its_delayed_ability_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = ability_card(g, item);
    let creatures = crate::targets::legal_objects(g, item);
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}
