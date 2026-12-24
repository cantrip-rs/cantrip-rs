use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, statics};
use cantrip_oracle as oracle;

/// "Other legendary creatures you control": as the earlier layers made them (CR 613.1f).
fn other_legendary_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && statics::other_creatures_you_control(q, source, affected, so_far)
}

/// Lifelink is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::CREATURE_YOU_CONTROL_EXPLOITS_A_CREATURE,
            effects::plus_one_counter_on_each_creature_you_control,
            "Whenever a creature you control exploits a creature, put a +1/+1 counter on each creature you control.",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        other_legendary_creatures_you_control,
        statics::grant_delayed_ability,
        "Other legendary creatures you control have exploit.",
    )],
    delayed: &[exploit::EXPLOIT],
    ..oracle::COLONEL_AUTUMN
};
