use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_delirium, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, create a 3/2 colorless Eldrazi Horror creature token" (CR 603.10a, 111.4): the token is made
/// under the controller of the creature that died, as the trigger resolves.
fn create_eldrazi_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELDRAZI_HORROR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_eldrazi_horror,
        "When this creature dies, create a 3/2 colorless Eldrazi Horror creature token.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_delirium,
        plus_pt::<3, 0>,
        "Delirium \u{2014} This creature gets +3/+0 as long as there are four or more card types among cards in your graveyard.",
    )],
    ..oracle::DESPERATE_SENTRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_HORROR];
