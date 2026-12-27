use cantrip_api::*;
use cantrip_mechanics::{foretell, targets, tokens};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. If it's an Elf, create two 1/1 green Elf Warrior
/// creature tokens." (CR 608.2c, 608.2h): whether it is an Elf is asked of it on the battlefield, so one that could not enter
/// is none.
fn return_then_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    let elf = g.words(item.object).subtype(Subtype::Elf);
    if g.obj(creature).zone.is(ZoneKind::Battlefield) && g.chars(creature).has_subtype(elf) {
        tokens::create(g, item.controller, &tokens::ELF_WARRIOR, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_then_elves),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{3}{B}")),
    ..oracle::RETURN_UPON_THE_TIDE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
