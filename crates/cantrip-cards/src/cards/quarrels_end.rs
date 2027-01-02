use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Draw two cards and create a 1/1 white Human Soldier creature token." (CR 121.1, 111.1, 608.2c): the draw, then the token.
fn draw_two_and_create_a_human_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.end_sentence();
    tokens::create_human_soldiers::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, discard a card." (CR 601.2b, 118.8)
    additional_cost: Some(discard_cards(1)),
    spell: spell(&[], draw_two_and_create_a_human_soldier),
    ..oracle::QUARRELS_END
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
