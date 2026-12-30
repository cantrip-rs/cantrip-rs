use cantrip_api::*;
use cantrip_mechanics::triggers::another_of_subtype_you_control_dies;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Whenever another Goblin you control is put into a graveyard from the battlefield" (CR 603.10a, 308): any other permanent
/// with the type, a creature or not, token or card, as it last was; "another" excludes this kindred Goblin itself.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Goblin) }>),
        effects::may_have_this_deal_n_damage_to_target::<1>,
        "Whenever another Goblin you control is put into a graveyard from the battlefield, you may have this enchantment deal 1 damage to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::BOGGART_SHENANIGANS
};
