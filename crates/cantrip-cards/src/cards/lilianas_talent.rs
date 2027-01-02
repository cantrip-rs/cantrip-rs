use cantrip_api::*;
use cantrip_mechanics::{attach, effects, graveyards, prevention, statics, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature deals damage to enchanted planeswalker" (CR 120.3c, 603.2, 109.2): any damage, combat or not, once
/// for each creature that deals it, the trigger's subject. A creature card discarded for an ability that deals damage is no creature.
fn a_creature_damages_the_enchanted_planeswalker(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Damage { source, target: Target::Object(damaged), amount, .. }
            if amount > 0 && q.obj(asker.source).attached_to == Some(damaged) && prevention::is_a_creature_as_a_source(q, source) =>
        {
            Fired::about(Target::Object(source))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLANESWALKER),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted planeswalker has \"\u{2212}8: Put all creature cards from all graveyards onto the battlefield under your control.\"",
    )],
    delayed: &[ability(
        loyalty(-8),
        graveyards::put_all_creature_cards_from_all_graveyards_onto_the_battlefield,
        "\u{2212}8: Put all creature cards from all graveyards onto the battlefield under your control.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_creature_damages_the_enchanted_planeswalker),
        effects::destroy_subject,
        "Whenever a creature deals damage to enchanted planeswalker, destroy that creature.",
    )],
    ..oracle::LILIANAS_TALENT
};
