use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Myr artifact creature token." (CR 111.1) as the ability's whole effect: one `MYR` under the
/// ability's controller, as it resolves (CR 603.3a).
fn create_a_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::MYR, 1)?;
    Ok(())
}

/// "When this artifact is put into a graveyard from the battlefield, you may pay {W}. If you do, draw a card." (CR 603.2, 603.10a):
/// the trigger looks back on the artifact as it last was on the battlefield, so the sacrifice above fires it too.
fn may_pay_white_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_draw(g, item, Cost::mana(mana("{W}")))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(TAP).and(SACRIFICE_THIS), create_a_myr, "{1}, {T}, Sacrifice this artifact: Create a 1/1 colorless Myr artifact creature token."),
        triggered(triggers::THIS_DIES, may_pay_white_to_draw, "When this artifact is put into a graveyard from the battlefield, you may pay {W}. If you do, draw a card."),
    ],
    ..oracle::ORIGIN_SPELLBOMB
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];
