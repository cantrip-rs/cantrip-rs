use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: You gain 1 life for each Elf on the battlefield." (CR 608.2h, 205.3): every permanent that is an Elf, whoever
/// controls it and whether or not it is a creature (CR 308.2), counted through the layers as the ability resolves. "Elf" is
/// read through the source's words (CR 612.2).
fn gain_a_life_for_each_elf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(elf)).count();
    g.gain_life(item.controller, elves as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, gain_a_life_for_each_elf, "{T}: You gain 1 life for each Elf on the battlefield.")],
    ..oracle::WELLWISHER
};
