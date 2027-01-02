use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, exile target nonland permanent an opponent controls until this Aura leaves the battlefield." (CR 603.6a,
/// 610.3): as in Faith Unbroken. "Enchanted creature has ward {2}." (CR 702.21a, 113.8): the ward is listed in `delayed` and given
/// to the enchanted creature by its own static ability, so it is that creature's ability while the Aura stays attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this Aura enters, exile target nonland permanent an opponent controls until this Aura leaves the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    delayed: &[triggers::ward_mana_and_life::<2, 0>(
        "Ward {2}. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Enchanted creature has ward {2}.",
    )],
    ..oracle::CHAINS_OF_CUSTODY
};
