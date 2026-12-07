use cantrip_api::*;
use cantrip_mechanics::statics::your_creatures_with_plus_one_counters;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a player" (CR 510.2, 603.2), the creature the trigger's subject
/// ("that creature"): one trigger for each creature and player.
fn creature_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)?;
    let Event::Damage { source: from, .. } = event else { return None };
    Fired::about(Target::Object(*from))
}

/// "... have reach and trample" (CR 702.17, 702.19, layer 6).
fn have_reach_and_trample(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Reach).with(Keyword::Trample);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_deals_combat_damage_to_player),
        effects::plus_one_counter_on_that_permanent,
        "Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that creature.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_with_plus_one_counters,
        have_reach_and_trample,
        "Creatures you control with +1/+1 counters on them have reach and trample.",
    )],
    ..oracle::SPHERE_GRID
};
