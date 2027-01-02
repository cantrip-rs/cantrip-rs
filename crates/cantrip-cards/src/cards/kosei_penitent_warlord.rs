use cantrip_api::*;
use cantrip_mechanics::{effects, station, triggers};
use cantrip_oracle as oracle;

/// "As long as Kosei is enchanted, equipped, and has a counter on it" (CR 303.4b, 301.5a, 122.1): an Aura and an Equipment, anyone's,
/// and a counter of any kind.
fn itself_enchanted_equipped_and_with_a_counter(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let attached = |kind: Subtype| view.state().battlefield().iter().any(|&id| view.state().obj(id).attached_to == Some(source) && view.chars(id).has_subtype(kind));
    source == affected && view.state().obj(source).has_counters() && attached(Subtype::Aura) && attached(Subtype::Equipment)
}

/// "You draw that many cards and Kosei deals that much damage to each other opponent."
fn draw_and_damage_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, item.matched_damage_amount());
    effects::this_deals_that_much_damage_to_each_other_opponent(g, item)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_enchanted_equipped_and_with_a_counter,
        station::has::<0>,
        "As long as Kosei is enchanted, equipped, and has a counter on it, Kosei has \"Whenever Kosei deals combat damage to an opponent, you draw that many cards and Kosei deals that much damage to each other opponent.\"",
    )],
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
        draw_and_damage_the_others,
        "Whenever Kosei deals combat damage to an opponent, you draw that many cards and Kosei deals that much damage to each other opponent.",
    )
    .damage_amount()],
    ..oracle::KOSEI_PENITENT_WARLORD
};
