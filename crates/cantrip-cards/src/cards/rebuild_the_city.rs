use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Create three tokens that are copies of it, except they're 3/3 creatures in addition to their other types and they have vigilance and
/// menace" (CR 707.2, 707.9b): the exceptions are copiable values, so a copy of one of the tokens has them too. All three are created
/// at once.
fn three_living_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g
        .copiable_values(land)
        .with_type(CardType::Creature)
        .sized(3, 3)
        .with_keyword(Keyword::Vigilance)
        .with_keyword(Keyword::Menace);
    g.create_token_copies_of(values, item.controller, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::LAND], three_living_copies), ..oracle::REBUILD_THE_CITY };
