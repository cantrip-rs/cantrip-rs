use cantrip_api::*;
use cantrip_mechanics::{lands, reinforce};
use cantrip_oracle as oracle;

/// "As this land enters, you may reveal a Kithkin card from your hand. If you don't, this land enters tapped." The reveal
/// helper takes two subtypes and asks for a card of either; both are Kithkin here (CR 614.12, 701.20a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White]), "{T}: Add {W}."),
        reinforce::ability::<1>(
            mana("{1}{W}"),
            "Reinforce 1—{1}{W} ({1}{W}, Discard this card: Put a +1/+1 counter on target creature.)",
        ),
    ],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Kithkin) }, { lands::sub(Subtype::Kithkin) }>),
    ..oracle::RUSTIC_CLACHAN
};
