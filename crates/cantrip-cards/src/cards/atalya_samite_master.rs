use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next X damage that would be dealt to target creature this turn" (CR 615.7). X is the announced X.
fn prevent_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, item.x);
    Ok(())
}

static MODES: ModalDef = modes(&[
    mode(prevent_x, "Prevent the next X damage that would be dealt to target creature this turn.").targets(&[targets::CREATURE]),
    mode(effects::gain_x_life, "You gain X life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(
        cost("{X}, {T}"),
        &MODES,
        "{X}, {T}: Choose one —\n• Prevent the next X damage that would be dealt to target creature this turn. Spend only white mana on X.\n• You gain X life. Spend only white mana on X.",
    )
    .x_mana(XMana::only(Mana::W))],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next X damage that would be dealt to target creature this turn.")],
    ..oracle::ATALYA_SAMITE_MASTER
};
