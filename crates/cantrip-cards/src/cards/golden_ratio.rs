use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw a card for each different power among creatures you control." (CR 121.2, 608.2h, 613): the controller draws one card
/// for each distinct power among the creatures they control as this resolves; two creatures with the same power count once.
fn draw_for_each_different_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut powers: Vec<i32> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .filter_map(|id| g.chars(id).power)
        .collect();
    powers.sort_unstable();
    powers.dedup();
    effects::draw(g, item, powers.len() as u32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_for_each_different_power), ..oracle::GOLDEN_RATIO };
