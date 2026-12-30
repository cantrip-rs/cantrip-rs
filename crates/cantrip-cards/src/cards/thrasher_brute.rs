use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Warrior your team controls enters, target opponent loses 1 life and you gain 1 life." (CR 603.1,
/// 115.1): the target opponent is chosen when the ability is put on the stack; the game has no teams, so your team is you alone and the
/// Warriors are those you control. Entering triggers the ability once for each of them.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(
            EventMask::ZONE_CHANGE,
            triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Warrior) }>,
        ),
        effects::target_player_loses_n_life_you_gain_n::<1>,
        "Whenever this creature or another Warrior your team controls enters, target opponent loses 1 life and you gain 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::THRASHER_BRUTE
};
