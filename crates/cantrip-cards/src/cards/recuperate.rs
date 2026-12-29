use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Choose one — • You gain 6 life. • Prevent the next 6 damage that would be dealt to target creature this turn" (CR 700.2): one mode
/// chosen as the spell is cast, its target chosen with it.
static MODAL: ModalDef = modes(&[
    mode(effects::gain_life_amount::<6>, "You gain 6 life."),
    mode(prevention::prevent_the_next_damage_to_first_target::<6>, "Prevent the next 6 damage that would be dealt to target creature this turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 6 damage that would be dealt to target creature this turn.")],
    ..oracle::RECUPERATE
};
