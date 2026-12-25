use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, tokens};
use cantrip_oracle as oracle;

/// The X/X colorless Horror artifact creature token.
pub static HORROR: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Horror)
};

/// "Two target players exchange life totals. You create an X/X colorless Horror artifact creature token, where X is the difference between
/// those players' life totals": the difference after the exchange (the ruling), the same as before it when nothing changed the
/// gain or the loss, and also when no exchange could be made. With one of the players an illegal target there is no
/// exchange, and no difference to know (CR 608.2b).
fn exchange_then_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [a, b] = targets::legal_players(g, item)[..] else { return Ok(()) };
    exchange::life_totals(g, a, b);
    g.end_sentence();
    let x = (g.state().player(a).life - g.state().player(b).life).abs();
    tokens::create_sized(g, item.object, item.controller, &HORROR, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER.between(2, 2)], exchange_then_horror), ..oracle::PROFANE_TRANSFUSION };

pub static EXTRA: &[&CardDef] = &[&HORROR];
