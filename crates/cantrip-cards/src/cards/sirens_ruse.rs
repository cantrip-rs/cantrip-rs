use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_objects, targets};
use cantrip_oracle as oracle;

/// "Exile target creature you control, then return that card to the battlefield under its owner's control. If a Pirate was exiled this
/// way, draw a card." (CR 608.2c, 400.7, 608.2h): a Pirate as it was exiled, a token too, whether or not it returns (the ruling); one
/// a replacement effect sent elsewhere was not exiled (CR 614.6).
fn ruse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let pirate = g.chars(creature).has_subtype(g.words(item.object).subtype(Subtype::Pirate));
    exile_and_return_objects(g, &[creature])?;
    g.end_sentence();
    if pirate && g.obj(creature).became.is_some_and(|new| g.obj(new).zone.is(ZoneKind::Exile)) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], ruse), ..oracle::SIRENS_RUSE };
