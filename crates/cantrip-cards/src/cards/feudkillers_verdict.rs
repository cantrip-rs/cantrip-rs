use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 5/5 white Giant Warrior creature token (CR 111.4).
static GIANT_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    ..token!(Giant Warrior)
};

/// "You gain 10 life. Then if you have more life than an opponent, create a 5/5 white Giant Warrior creature token" (CR 119.3,
/// 111.1): the life totals are compared after the gain, and one opponent with less life than the controller is enough.
fn gain_ten_then_giant_warrior_if_ahead_of_an_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 10);
    g.end_sentence();
    let mine = g.state().player(item.controller).life;
    if g.state().opponents(item.controller).any(|opponent| mine > g.state().player(opponent).life) {
        tokens::create(g, item.controller, &GIANT_WARRIOR, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_ten_then_giant_warrior_if_ahead_of_an_opponent),
    ..oracle::FEUDKILLERS_VERDICT
};

/// The token is registered with the card table so that `tokens::create` can find it (`build.rs` reads `EXTRA`).
pub static EXTRA: &[&CardDef] = &[&GIANT_WARRIOR];
