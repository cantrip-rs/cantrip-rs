use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, untap_enchanted};
use cantrip_mechanics::{statics, targets, triggers};
use cantrip_oracle as oracle;

/// "If enchanted creature is a Wolf or Werewolf" (CR 603.4): asked as the Aura enters and again as the ability resolves, of the
/// creature the Aura is attached to, or, if the Aura has left the battlefield, the one it was attached to as it left (CR 608.2h).
fn enchanted_creature_is_a_wolf_or_werewolf(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).attached_to.is_some_and(|creature| targets::is_wolf_or_werewolf(q, asker.source, creature))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        untap_enchanted,
        "When this Aura enters, if enchanted creature is a Wolf or Werewolf, untap that creature.",
    )
    .condition(enchanted_creature_is_a_wolf_or_werewolf)],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_vigilance, "Enchanted creature has vigilance."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2.").continues(),
    ],
    ..oracle::HOWL_OF_THE_HUNT
};
