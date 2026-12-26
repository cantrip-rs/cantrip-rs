use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "+2: Create a Giant Badger token." The Oracle card of that name (CR 111.11).
fn create_a_giant_badger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &super::giant_badger::CARD, 1, false)?;
    Ok(())
}

/// "−3: Mill three cards. Put all permanent cards from among them into your hand." The milled cards wherever they were put
/// (CR 701.17c).
fn mill_three_permanents_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 3);
    g.end_sentence();
    let permanents: Vec<ObjectId> = milled.into_iter().filter(|&card| targets::is_permanent_card(&g.chars(card))).collect();
    g.return_to_hand(&permanents);
    Ok(())
}

/// "−8: Until end of turn, creatures you control have base power and toughness 8/8 and gain trample." (CR 613.4b, 611.2c).
fn eight_eight_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        effects::creatures_you_control_have_base_pt(g, item, 8);
        effects::creatures_you_control_gain(g, item, &[Keyword::Trample]);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            create_a_giant_badger,
            "+2: Create a Giant Badger token. (It's a {1}{G}{G} 2/2 Badger creature with \"Whenever this token blocks, it gets +2/+2 until end of turn.\")",
        ),
        ability(loyalty(-3), mill_three_permanents_to_hand, "\u{2212}3: Mill three cards. Put all permanent cards from among them into your hand."),
        ability(
            loyalty(-8),
            eight_eight_and_trample,
            "\u{2212}8: Until end of turn, creatures you control have base power and toughness 8/8 and gain trample.",
        ),
    ],
    ..oracle::GREENSLEEVES
};
