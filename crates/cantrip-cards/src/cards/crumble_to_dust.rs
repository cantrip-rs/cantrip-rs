use cantrip_api::*;
use cantrip_mechanics::{devoid, library, targets};
use cantrip_oracle as oracle;

/// "Exile target nonbasic land. Search its controller's graveyard, hand, and library for any number of cards with the same name as that
/// land and exile them. Then that player shuffles." (CR 701.23, 201.2a): the controller and the name are the land's as it last was on the
/// battlefield (CR 608.2h), read before it is exiled. With the target illegal nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(land);
    let names = library::object_names(g, land);
    g.exile(land);
    library::exile_any_number_named_from_graveyard_hand_and_library(g, item.controller, controller, item.object, &names)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::NONBASIC_LAND], effect),
    ..oracle::CRUMBLE_TO_DUST
};
