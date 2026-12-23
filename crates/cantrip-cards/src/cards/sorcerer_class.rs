use cantrip_api::*;
use cantrip_mechanics::{class, effects, history, statics, triggers};
use cantrip_oracle as oracle;

/// "Draw two cards, then discard two cards" (CR 121.1, 701.9a).
fn draw_two_then_discard_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_then_discard::<2, 2>(g, item)
}

/// "That spell deals damage to each opponent equal to the number of instant and sorcery spells you've cast this turn" (CR 120.3a):
/// the spell the trigger is about is the source, as it last existed if it has left the stack (CR 608.2h), and the spells are counted
/// as the ability resolves, those cast before the Class was level 3 among them.
fn the_spell_damages_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let cast = history::instants_and_sorceries_cast_this_turn(g, item.controller) as u32;
    let hits: Vec<(ObjectId, Target, u32)> = g.state().opponents(item.controller).map(|p| (spell, Target::Player(p), cast)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, draw_two_then_discard_two, "When this Class enters, draw two cards, then discard two cards."),
        class::level_two("{U}{R}", "{U}{R}: Level 2"),
        class::level_three("{3}{U}{R}", "{3}{U}{R}: Level 3"),
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            the_spell_damages_each_opponent,
            "Whenever you cast an instant or sorcery spell, that spell deals damage to each opponent equal to the number of instant and sorcery spells you've cast this turn.",
        )
        .only_if(class::level_at_least::<3>),
    ],
    statics: &[static_ability(
        Layer::Ability,
        class::your_creatures_at_level::<2>,
        statics::grant_delayed_ability,
        "Creatures you control have \"{T}: Add {U} or {R}. Spend this mana only to cast an instant or sorcery spell or to gain a Class level.\"",
    )],
    delayed: &[mana_ability(
        TAP,
        add_one_of(&[Color::Blue, Color::Red]).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS_OR_CLASS_LEVELS),
        "{T}: Add {U} or {R}. Spend this mana only to cast an instant or sorcery spell or to gain a Class level.",
    )],
    ..oracle::SORCERER_CLASS
};
