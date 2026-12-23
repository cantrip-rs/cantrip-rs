use cantrip_api::*;
use cantrip_mechanics::effects::gain_matched_damage_life;
use cantrip_oracle as oracle;

/// Combat damage dealt by a creature you control; the creature is the subject, so damage in one event sums per creature.
fn creature_you_control_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.controller(*source) == me.controller && q.chars(*source).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage),
        gain_matched_damage_life,
        "Whenever a creature you control deals combat damage, you gain that much life.",
    )
    .damage_amount()
    .sums_per_subject()],
    ..oracle::NOBLE_PURPOSE
};
