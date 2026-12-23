use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, create two 1/1 white Cat creature tokens with lifelink that are tapped and attacking." (CR 508.4).
/// Their controller chooses what each one attacks as it enters; the shared Cat token with lifelink is used.
fn create_two_attacking_lifelink_cats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cat = g.card_id(&tokens::CAT_LIFELINK);
    create_attacking_of_your_choice(g, item.controller, item.object, cat, 2, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        create_two_attacking_lifelink_cats,
        "Whenever this creature attacks, create two 1/1 white Cat creature tokens with lifelink that are tapped and attacking.",
    )],
    ..oracle::LEONIN_WARLEADER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_LIFELINK];
