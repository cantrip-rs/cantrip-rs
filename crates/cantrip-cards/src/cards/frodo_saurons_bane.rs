use cantrip_api::*;
use cantrip_mechanics::{targets, the_ring, triggers};
use cantrip_oracle as oracle;

const ROGUE_TEXT: &str = "Whenever this creature deals combat damage to a player, that player loses the game if the Ring has tempted you four or more times this game. Otherwise, the Ring tempts you.";

/// "That player loses the game if the Ring has tempted you four or more times this game. Otherwise, the Ring tempts you."
/// (CR 104.3e, 701.54a): the number is the history's, read as this resolves; "that player" is the trigger's subject.
fn lose_or_be_tempted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if the_ring::tempted_at_least(g, item.controller, 4) {
        g.lose_game(player);
        return Ok(());
    }
    the_ring::tempts(g, item.controller, item.object)
}

/// Whether the source is on the battlefield and is a `subtype` as this resolves (the ruling of 2023-06-16), the word read
/// through its text (CR 612.2).
fn this_is_a(g: &dyn Game, source: ObjectId, subtype: Subtype) -> bool {
    targets::permanent(g, source) && g.chars(source).has_subtype(g.words(source).subtype(subtype))
}

/// The creature types become `kinds`, replacing all it had (CR 205.1a, 613.1d), with no duration (CR 611.2a).
fn become_types(g: &mut dyn Game, source: ObjectId, kinds: [Subtype; 2]) {
    let words = g.words(source);
    g.add_effect(source, source, EffectKind::LoseAllCreatureTypes, Duration::Indefinite);
    let [first, second] = kinds;
    g.add_effect(source, source, EffectKind::AddSubtype(words.subtype(first)), Duration::Indefinite);
    g.add_effect(source, source, EffectKind::AddSubtype(words.subtype(second)), Duration::Indefinite);
}

/// "If Frodo is a Citizen, it becomes a Halfling Scout with base power and toughness 2/3 and lifelink."
fn become_scout(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !this_is_a(g, item.object, Subtype::Citizen) {
        return Ok(());
    }
    instruction(g, |g| {
        become_types(g, item.object, [Subtype::Halfling, Subtype::Scout]);
        g.add_effect(item.object, item.object, EffectKind::SetPt(2, 3), Duration::Indefinite);
        g.add_effect(item.object, item.object, EffectKind::AddKeywords(Keywords::of(&[Keyword::Lifelink])), Duration::Indefinite);
    });
    Ok(())
}

/// "If Frodo is a Scout, it becomes a Halfling Rogue with [the ability]": the base power and lifelink of the first stay.
fn become_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !this_is_a(g, item.object, Subtype::Scout) {
        return Ok(());
    }
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        become_types(g, item.object, [Subtype::Halfling, Subtype::Rogue]);
        g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W/B}{W/B}"), become_scout, "{W/B}{W/B}: If Frodo is a Citizen, it becomes a Halfling Scout with base power and toughness 2/3 and lifelink."),
        ability(cost("{B}{B}{B}"), become_rogue, "{B}{B}{B}: If Frodo is a Scout, it becomes a Halfling Rogue with \"Whenever this creature deals combat damage to a player, that player loses the game if the Ring has tempted you four or more times this game. Otherwise, the Ring tempts you.\""),
    ],
    delayed: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, lose_or_be_tempted, ROGUE_TEXT)],
    ..oracle::FRODO_SAURONS_BANE
};
