use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::target_player_gains::<3>, "Target player gains 3 life.").targets(&[targets::PLAYER]),
    mode(prevention::prevent_the_next_damage_to_first_target::<3>, "Prevent the next 3 damage that would be dealt to any target this turn.").targets(&[targets::ANY]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt to any target this turn.")],
    ..oracle::HEALING_SALVE
};
