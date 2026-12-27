use cantrip_api::*;
use cantrip_mechanics::{effects, players, targets};
use cantrip_oracle as oracle;

fn draw_two_then_opponents_may_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 2);
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    players::each_may_scry_one(g, item, &opponents)
}

/// "Exile target creature or enchantment. If it wasn't an Aura, create a token that's a copy of it, except it's a 1/1 white Spirit creature
/// with flying in addition to its other types" (CR 707.2, 707.9b, 608.2h): it is an Aura or not as it last was on the battlefield,
/// and the copy is of its copiable values there: one token, however many cards the permanent became in exile (a merged one, CR 731.3c). White replaces its
/// colors; Spirit and creature are added to its types.
fn exile_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    if g.chars(permanent).has_subtype(words.subtype(Subtype::Aura)) {
        g.exile(permanent);
        return Ok(());
    }
    let values = g
        .copiable_values(permanent)
        .with_type(CardType::Creature)
        .with_subtype(words.subtype(Subtype::Spirit))
        .colored(words.colors(ColorSet::of(Color::White)))
        .sized(1, 1)
        .with_keyword(Keyword::Flying);
    g.exile(permanent);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            effects::each_opponent_loses_life_you_gain_life::<3>,
            "+2: Each opponent loses 3 life and you gain 3 life.",
        ),
        ability(loyalty(0), draw_two_then_opponents_may_scry, "0: You draw two cards. Then each opponent may scry 1."),
        ability(
            loyalty(-3),
            exile_and_copy,
            "\u{2212}3: Exile target creature or enchantment. If it wasn't an Aura, create a token that's a copy of it, except it's a 1/1 white Spirit creature with flying in addition to its other types.",
        )
        .targets(&[target(targets::creature_or_enchantment)]),
    ],
    ..oracle::KAYA_INTANGIBLE_SLAYER
};
