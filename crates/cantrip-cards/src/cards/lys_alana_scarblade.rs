use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Discard an Elf card" (CR 701.9, 118.3): a card in your hand that is an Elf, read through the words of this card's text.
fn elf_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Elf))
}

/// "Target creature gets -X/-X until end of turn, where X is the number of Elves you control." X is counted as the ability
/// resolves (CR 608.2h), Lys Alana herself among them (the ruling); the effect is fixed from then on (CR 611.2a).
fn shrink_by_your_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let x = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(elf)).count() as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{T}").and(discard(1, elf_card)), shrink_by_your_elves, "{T}, Discard an Elf card: Target creature gets -X/-X until end of turn, where X is the number of Elves you control.")
        .targets(&[targets::CREATURE])],
    ..oracle::LYS_ALANA_SCARBLADE
};
