use cantrip_api::*;
use cantrip_mechanics::statics::{self, cant_be_countered, your_spells_of_types};
use cantrip_oracle as oracle;

/// "Green spells you control" (CR 105.2, 613.1f): a spell on the stack that the controller of this permanent controls and that
/// is green, the word read through this card's text (CR 612.2).
fn green_spells_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_spells_of_types::<{ statics::ANY_SPELL }>(q, source, affected, so_far) && so_far.colors.has(q.words(source).color(Color::Green))
}

/// "Until end of turn, each Elf creature you control has base power and toughness 5/5 and becomes a Dinosaur in addition to
/// its other creature types." The creatures are those there as this resolves (CR 611.2c: characteristics are changed); base
/// power and toughness are set in layer 7b, so counters and pumps still count (the rulings), and Dinosaur is added with no
/// ability lost (the rulings).
fn elves_become_dinosaurs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (elf, dinosaur) = (words.subtype(Subtype::Elf), words.subtype(Subtype::Dinosaur));
    let elves: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(elf))
        .collect();
    instruction(g, |g| {
        for &id in &elves {
            g.add_effect(item.object, id, EffectKind::SetPt(5, 5), Duration::EndOfTurn);
            g.add_effect(item.object, id, EffectKind::AddSubtype(dinosaur), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "This spell can't be countered" is the core keyword CantBeCountered.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, green_spells_you_control, cant_be_countered, "Green spells you control can't be countered.")
        .everywhere()],
    abilities: &[ability(
        cost("{4}{G}{G}"),
        elves_become_dinosaurs,
        "{4}{G}{G}: Until end of turn, each Elf creature you control has base power and toughness 5/5 and becomes a Dinosaur in addition to its other creature types.",
    )],
    ..oracle::ALLOSAURUS_SHEPHERD
};
