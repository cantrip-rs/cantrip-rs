use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — • Naya Charm deals 3 damage to target creature. • Return target card from a graveyard to its owner's hand.
/// • Tap all creatures target player controls." (CR 700.2)
static MODES: ModalDef = modes(&[
    mode(effects::damage_first_target::<3>, "Naya Charm deals 3 damage to target creature.").targets(&[targets::CREATURE]),
    mode(effects::return_first_target_to_hand, "Return target card from a graveyard to its owner's hand.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
    mode(effects::tap_all_creatures_target_player_controls, "Tap all creatures target player controls.").targets(&[targets::PLAYER]),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODES), ..oracle::NAYA_CHARM };
