use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature. Enchanted creature has "{1}{W}, {T}: You gain 3 life."" (CR 613.1f, layer 6): the granted ability is the
/// Aura's delayed ability, so it is granted and lost with the Aura. The ability is the
/// creature's, so its controller activates it and gains the life (CR 602.2).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(cost("{1}{W}").and(TAP), effects::gain_three_life, "{1}{W}, {T}: You gain 3 life.")],
    statics: &[static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, "Enchanted creature has \"{1}{W}, {T}: You gain 3 life.\"")],
    ..oracle::EPHARAS_RADIANCE
};
