use cantrip_api::*;
use cantrip_mechanics::{effects, goad, library};
use cantrip_oracle as oracle;

/// "Choose a creature card name, then goad all creatures with a name chosen for this enchantment" (CR 201.4, 607.2d, 701.15a): the
/// name joins those the earlier chapters chose for this Saga. With the Saga gone the name is still chosen, and the ones chosen
/// before are read off it as it last was (CR 608.2h). An unscripted player names an opponent's creature.
fn name_a_creature_and_goad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let saga = g.linked(item);
    let creatures: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let suggestion = creatures.iter().copied().find(|&id| g.controller(id) != item.controller && !g.obj(id).face_down).map(|id| g.chars(id).card);
    let chosen = effects::name_a_card(g, item, NameKind::CREATURE, suggestion)?;
    let mut names = g.state().chosen_cards(saga);
    if let Some(name) = chosen {
        g.remember_another_chosen_name(saga, name);
        names.push(name);
    }
    let goaded: Vec<ObjectId> = creatures.into_iter().filter(|&id| names.iter().any(|&name| library::object_has_name(g, id, name))).collect();
    goad::goad_each(g, item, &goaded);
    Ok(())
}

const CHAPTER: &str = "I, II, III \u{2014} Choose a creature card name, then goad all creatures with a name chosen for this enchantment. (Until your next turn, they attack each combat if able and attack a player other than you if able.)";

pub static CARD: CardDef = CardDef {
    abilities: &[chapter(1, name_a_creature_and_goad, CHAPTER), chapter(2, name_a_creature_and_goad, CHAPTER), chapter(3, name_a_creature_and_goad, CHAPTER)],
    ..oracle::DAY_OF_THE_MOON
};
