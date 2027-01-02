use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_of_subtype};
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature token." (CR 603.10a, 111.1): the
/// batch of cards that left together triggers it once (`once_per_batch`).
fn a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIRIT_3_2_RED_WHITE, 1)?;
    Ok(())
}

/// "Spirits you control get +1/+0." (CR 613.1f, 613.4c): a layer 7c effect over the Spirits you control.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_of_subtype::<{ lands::sub(Subtype::Spirit) }>,
        plus_pt::<1, 0>,
        "Spirits you control get +1/+0.",
    )],
    abilities: &[triggered(triggers::CARDS_LEAVE_YOUR_GRAVEYARD, a_spirit, "Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature token.").once_per_batch()],
    ..oracle::QUINTORIUS_FIELD_HISTORIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_3_2_RED_WHITE];
