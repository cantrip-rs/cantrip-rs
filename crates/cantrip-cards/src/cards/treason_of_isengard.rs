use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Put up to one target instant or sorcery card from your graveyard on top of your library." then "Amass Orcs 2." (CR 701.47a).
fn put_on_top_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_first_target_on_top_of_library(g, item)?;
    amass_orcs::<2>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD.optional()], put_on_top_then_amass),
    ..oracle::TREASON_OF_ISENGARD
};
