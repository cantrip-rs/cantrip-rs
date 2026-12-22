use cantrip_api::*;
use cantrip_mechanics::{bushido, effects};
use cantrip_oracle as oracle;

/// A Samurai, read through this card's words (CR 612): any permanent with the type.
fn samurai(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Samurai))
}

/// "Samurai creatures you control gain double strike until end of turn" (CR 611.2c): those there as it resolves.
fn double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let samurai = g.words(item.object).subtype(Subtype::Samurai);
    effects::creatures_you_control_where_gain(g, item, &[Keyword::DoubleStrike], |g, id| g.chars(id).has_subtype(samurai));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<2>("Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)"),
        ability(cost("{2}{R}").and(sacrifice(1, samurai)), double_strike, "{2}{R}, Sacrifice a Samurai: Samurai creatures you control gain double strike until end of turn."),
    ],
    ..oracle::IIZUKA_THE_RUTHLESS
};
