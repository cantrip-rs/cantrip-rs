use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target Cleric card from your graveyard" (CR 115.1, 205.3): a card in the asker's own graveyard with the Cleric subtype.
fn cleric_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Cleric])
}

/// "Choose one —" (CR 700.2): exactly one mode is carried out, chosen as the spell is cast, each with its own target.
/// "Target Cleric" says no other type, so any Cleric permanent is one, a kindred one that is no creature included (CR 109.2, 308.2).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target Cleric.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Cleric) }>)]),
    mode(effects::return_first_target_to_hand, "Return target Cleric card from your graveyard to your hand.")
        .targets(&[target(cleric_card_in_your_graveyard)]),
    mode(effects::target_player_loses_life::<2>, "Target player loses 2 life.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MISERY_CHARM };
