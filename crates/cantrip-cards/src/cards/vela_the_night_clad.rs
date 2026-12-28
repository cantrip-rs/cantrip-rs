use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever Vela or another creature you control leaves the battlefield" (CR 603.6c, 603.10a): Vela herself, or a creature that was
/// under her controller's control as it left, for any zone.
fn vela_or_another_creature_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_leaves(q, me.source, event).or_else(|| triggers::another_creature_you_control_leaves(q, me, event))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_intimidate, "Other creatures you control have intimidate.")],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, vela_or_another_creature_you_control_leaves),
        effects::each_opponent_loses_1_life,
        "Whenever Vela or another creature you control leaves the battlefield, each opponent loses 1 life.",
    )],
    ..oracle::VELA_THE_NIGHT_CLAD
};
