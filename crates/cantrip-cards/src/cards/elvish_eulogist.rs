use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Sacrifice this creature: You gain 1 life for each Elf card in your graveyard" (CR 119.3, 701.21a): the Elf cards are counted as
/// the ability resolves, after this creature has left the battlefield to pay its cost.
fn gain_one_life_for_each_elf_card_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves = g.graveyard_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(elf)).count() as i32;
    g.gain_life(item.controller, elves);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, gain_one_life_for_each_elf_card_in_your_graveyard, "Sacrifice this creature: You gain 1 life for each Elf card in your graveyard.")],
    ..oracle::ELVISH_EULOGIST
};
