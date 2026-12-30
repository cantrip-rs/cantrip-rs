use cantrip_api::*;
use cantrip_mechanics::{combat, cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

fn creature_spell(chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}

/// "You may cast the first creature spell you cast each turn as though it had flash." (CR 307.5, 702.8): its controller's first
/// creature spell of each turn, from wherever it is cast; one cast before The Blue Spirit came uses it up.
fn first_creature_spell_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && cost_reduction::first_spell_you_cast_this_turn(q, spell, caster, creature_spell)
}

/// "Whenever a nontoken creature you control enters during combat" (CR 603.2, 506.1): any step of the combat phase, as it enters.
fn nontoken_creature_you_control_enters_during_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if !combat::during_combat(q) {
        return None;
    }
    triggers::nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>(q, me, event)
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[first_creature_spell_you_cast],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nontoken_creature_you_control_enters_during_combat),
        effects::draw_a_card,
        "Whenever a nontoken creature you control enters during combat, draw a card.",
    )],
    ..oracle::THE_BLUE_SPIRIT
};
