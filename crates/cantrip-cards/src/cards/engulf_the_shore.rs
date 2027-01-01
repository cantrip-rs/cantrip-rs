use cantrip_api::*;
use cantrip_mechanics::permanents_with_subtype_you_control;
use cantrip_oracle as oracle;

/// "Return to their owners' hands all creatures with toughness less than or equal to the number of Islands you control."
/// (CR 608.2h, 101.4): the Islands are counted as it resolves, "Island" read through the words of the text (CR 612.2), and
/// every such creature, whoever controls it, is returned at once.
fn engulf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let island = g.words(item.object).subtype(Subtype::Island);
    let islands = permanents_with_subtype_you_control(g, item.controller, island) as i32;
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.toughness.is_some_and(|t| t <= islands)
        })
        .collect();
    g.return_to_hand(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], engulf), ..oracle::ENGULF_THE_SHORE };
