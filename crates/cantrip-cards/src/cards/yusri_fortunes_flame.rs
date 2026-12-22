use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// The coins are flipped at once. The way to cast given for five won is this turn's, and lasts though Yusri leaves (CR 611.2a).
fn flip_one_to_five_coins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let flips = choose::number(g, you, item.object, 1, 5, "Choose how many coins to flip")?;
    let won = g.flip_coins(you, flips).into_iter().filter(|&won| won).count() as u32;
    g.end_sentence();
    g.draw(you, won);
    g.end_sentence();
    let hits: Vec<_> = (won..flips).map(|_| (item.object, Target::Player(you), 2)).collect();
    g.damage_together(&hits);
    g.end_sentence();
    if won == 5 {
        g.give_a_way_this_turn(item, you, 0, false);
    }
    Ok(())
}

/// "Without paying their mana costs" (CR 118.9): any spell; a land is played, not cast (CR 305.1).
fn nothing_for_a_spell(q: &dyn Query, _: &Asker, card: ObjectId, _: PlayerId) -> Option<Cost> {
    (!q.chars(card).is(CardType::Land)).then_some(Cost::NONE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, flip_one_to_five_coins,
        "Whenever Yusri attacks, choose a number between 1 and 5. Flip that many coins. For each flip you win, draw a card. For each flip you lose, Yusri deals 2 damage to you. If you won five flips this way, you may cast spells from your hand this turn without paying their mana costs.")],
    lasting_ways: &[GrantedWay {
        text: "You may cast spells from your hand this turn without paying their mana costs.",
        cost: nothing_for_a_spell,
        from: ZoneKind::Hand,
        ..GrantedWay::CAST
    }],
    ..oracle::YUSRI_FORTUNES_FLAME
};
