use cantrip_api::*;
use cantrip_mechanics::{effects, ravenous};
use cantrip_oracle as oracle;

/// "Shieldwall \u{2014} Sacrifice this creature: Creatures you control with counters on them gain hexproof and indestructible until end
/// of turn." The creature is sacrificed as the cost, so it is not one of the creatures that gain (CR 602.2); the creatures
/// read are those with counters as the ability resolves, and the grant lasts until the end of the turn (CR 611.2c).
fn shieldwall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::Hexproof, Keyword::Indestructible], |g, id| g.obj(id).has_counters());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Tyrant Guard enters, if X is 5 or more, draw a card."),
        ability(SACRIFICE_THIS, shieldwall, "Shieldwall \u{2014} Sacrifice this creature: Creatures you control with counters on them gain hexproof and indestructible until end of turn."),
    ],
    ..oracle::TYRANT_GUARD
};
