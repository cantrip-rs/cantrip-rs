use cantrip_api::*;
use cantrip_mechanics::statics::itself_with_threshold;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each black permanent your opponents control" (CR 613.4c): every permanent under another player's
/// control that is black as the layers before leave it (CR 105.2), the color read through the words of this card's text (CR 612.2).
fn plus_one_for_each_black_permanent_your_opponents_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let black = q.words(source).color(Color::Black);
    let n = q.state().battlefield().iter().filter(|&&id| q.controller(id) != you && q.chars(id).colors.has(black)).count() as i32;
    chars.power = chars.power.map(|p| p + n);
    chars.toughness = chars.toughness.map(|t| t + n);
}

pub static CARD: CardDef = CardDef {
    // "Protection from black" (CR 702.16a): printed, so its color word is a word of its text (CR 612.2).
    protection: ColorSet::of(Color::Black),
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_one_for_each_black_permanent_your_opponents_control,
        "Threshold \u{2014} This creature gets +1/+1 for each black permanent your opponents control as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::NANTUKO_BLIGHTCUTTER
};
