use cantrip_api::*;
use cantrip_mechanics::{triggers, vote};
use cantrip_oracle as oracle;

/// The colors voted for, in the order of the card's `labels`.
const COLORS: [Color; 4] = [Color::Blue, Color::Black, Color::Red, Color::Green];

/// "This creature gains protection from each color with the most votes or tied for most votes" (CR 701.38a, 702.16a): granted
/// once, as the ability resolves, for as long as this creature is on the battlefield (CR 611.2a). The color words are the
/// ability's own, so a text change of it changes the color (CR 612.2).
fn vote_for_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let votes = vote::for_options::<4>(g, item, &CARD)?.map(|voters| count_u32(voters.len()));
    let words = g.words(item.object);
    let most = vote::most_votes(&COLORS, &votes).into_iter().fold(ColorSet::NONE, |set, color| set.with(words.color(color)));
    g.add_effect(item.object, item.object, EffectKind::Protection(most), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, vote_for_protection, "Will of the council — When this creature enters, starting with you, each player votes for blue, black, red, or green. This creature gains protection from each color with the most votes or tied for most votes.")],
    labels: &["blue", "black", "red", "green"],
    ..oracle::COUNCIL_GUARDIAN
};
