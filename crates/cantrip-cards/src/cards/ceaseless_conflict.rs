use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Destroy all creatures. Then create a 3/2 red and white Spirit creature token for each nontoken creature you controlled that
/// was destroyed this way." The nontoken creatures its controller controlled are told apart before anything is destroyed, since
/// a token is gone once it leaves the battlefield (CR 111.7, 704.5d); the count is the ones that really left (CR 608.2c), so an
/// indestructible creature makes no Spirit.
fn destroy_all_creatures_then_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let yours: Vec<ObjectId> =
        creatures.iter().copied().filter(|&id| !g.state().obj(id).token && g.controller(id) == item.controller).collect();
    let left = g.destroy_all(&creatures);
    g.end_sentence();
    let destroyed = left.permanents().iter().filter(|id| yours.contains(id)).count() as u32;
    tokens::create_by_rule(g, item.controller, &tokens::SPIRIT_3_2_RED_WHITE, destroyed, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_then_spirits),
    ..oracle::CEASELESS_CONFLICT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_3_2_RED_WHITE];
