use cantrip_api::*;
use cantrip_mechanics::offering::of_subtype;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice two Eldrazi: Return this card from your graveyard to your hand." It functions only in its owner's graveyard
/// (CR 113.6m), and the two Eldrazi are sacrificed as part of the cost (CR 118.3, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::annihilator::<1>("Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)"),
        ability(sacrifice(2, of_subtype::<{ lands::sub(Subtype::Eldrazi) }>), effects::return_this_to_hand, "Sacrifice two Eldrazi: Return this card from your graveyard to your hand.")
            .from(ZoneKind::Graveyard),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::ELDRAZI_RAVAGER
};
