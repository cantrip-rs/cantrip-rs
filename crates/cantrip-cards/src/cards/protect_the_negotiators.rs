use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, creatures_you_control, targets, tokens};
use cantrip_oracle as oracle;

/// "If this spell was kicked, create a 1/1 white Soldier creature token. Counter target spell unless its controller pays {1}
/// for each creature you control." (CR 702.33d, 608.2c, 118.12a): the token is made first and counts (its ruling).
fn protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        tokens::create(g, item.controller, &tokens::SOLDIER, 1)?;
    }
    g.end_sentence();
    let creatures = creatures_you_control(g, item.controller) as u32;
    counter_unless_pays(g, item, 0, generic(creatures))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{W}")),
    spell: spell(&[targets::SPELL], protect),
    ..oracle::PROTECT_THE_NEGOTIATORS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
