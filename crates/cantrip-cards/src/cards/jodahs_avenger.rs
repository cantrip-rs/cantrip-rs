use cantrip_api::*;
use cantrip_mechanics::{effects, pump};
use cantrip_oracle as oracle;

/// "Until end of turn, this creature gets -1/-1 and gains your choice of double strike, protection from red, vigilance, or
/// shadow" (CR 608.2d, 611.2a, 613.4c, 702.4, 702.16, 702.20, 702.28). The choice is made as the ability resolves; the -1/-1 and
/// the keyword or protection are made in one instruction, both from the ability's source. The color is
/// the source's word (CR 612.1).
fn shrink_and_gain_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let red = g.words(item.object).color(Color::Red);
    let labels = (0..4u8).map(|option| Label::Card(card, option)).collect();
    let choice = cantrip_mechanics::choose::one_of(g, item.controller, item.object, labels)?;
    instruction(g, |g| {
        pump(g, item.object, item.object, -1, -1);
        match choice {
            0 => effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::DoubleStrike),
            1 => g.add_effect(item.object, item.object, EffectKind::Protection(ColorSet::of(red)), Duration::EndOfTurn),
            2 => effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Vigilance),
            _ => effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Shadow),
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{0}"),
        shrink_and_gain_your_choice,
        "{0}: Until end of turn, this creature gets -1/-1 and gains your choice of double strike, protection from red, vigilance, or shadow.",
    )],
    labels: &["Double strike", "Protection from red", "Vigilance", "Shadow"],
    ..oracle::JODAHS_AVENGER
};
