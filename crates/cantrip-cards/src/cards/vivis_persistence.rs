use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each
/// opponent."" (CR 111.1).
fn wizard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WIZARD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], wizard),
    abilities: &[triggered(
        triggers::YOUR_COMMANDER_ENTERS_OR_ATTACKS,
        |g, item| effects::may_pay_to_return_this_to_hand(g, item, cost("{2}")),
        "Whenever your commander enters or attacks, you may pay {2}. If you do, return this card from your graveyard to your hand.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::VIVIS_PERSISTENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WIZARD];
