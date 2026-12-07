use cantrip_api::*;
use cantrip_mechanics::effects::gain_life_equal_to_subject_toughness;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control enters, you gain life equal to that creature's toughness."
/// (CR 603.6a, 119.3): this creature itself, whatever it is as it enters (CR 700.7; a Food under Supper for Spiders has
/// no toughness and gains nothing, CR 208.3), or another creature under the controller's control as it entered, a token
/// too; the trigger is about the entering creature, whose toughness is read as the ability resolves, or as it last
/// existed on the battlefield (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
        gain_life_equal_to_subject_toughness,
        "Whenever this creature or another creature you control enters, you gain life equal to that creature's toughness.",
    )],
    ..oracle::VERDANT_SUNS_AVATAR
};
