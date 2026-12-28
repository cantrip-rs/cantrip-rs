use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each combat, other Clues you control become 6/6 Plant creatures in addition to their other types until end
/// of turn" (CR 603.2, 205.1b, 613.1d, 613.4b, 611.2c): the Clues the controller has as this resolves, Tangletrove Kelp itself left out
/// (it is a Clue too, by its own subtype). Each gets the creature type, the Plant subtype (read through the source's text, CR 612) and a
/// layer 7b setting effect, one instruction per Clue. A Clue that comes later in the turn is not affected.
fn other_clues_become_6_6_plants(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let clues: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).has_subtype(Subtype::Clue))
        .collect();
    g.one_instruction(&mut |g| {
        for &clue in &clues {
            g.add_effect(item.object, clue, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::EndOfTurn);
            effects::becomes_subtype_until_end_of_turn(g, item.object, clue, Subtype::Plant);
            g.add_effect(item.object, clue, EffectKind::SetPt(6, 6), Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            triggers::EACH_BEGINNING_OF_COMBAT,
            other_clues_become_6_6_plants,
            "At the beginning of each combat, other Clues you control become 6/6 Plant creatures in addition to their other types until end of turn.",
        ),
        // "{2}, Sacrifice this creature: Draw a card." (CR 602.2, 701.21a).
        ability(cost("{2}").and(SACRIFICE_THIS), effects::draw_a_card, "{2}, Sacrifice this creature: Draw a card."),
    ],
    ..oracle::TANGLETROVE_KELP
};
