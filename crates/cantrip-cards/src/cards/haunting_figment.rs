use cantrip_api::*;
use cantrip_mechanics::statics::have_cant_be_blocked;
use cantrip_oracle as oracle;

/// "This creature can't be blocked as long as you've cast an instant or sorcery spell this turn" (CR 611.3a, 601.2i, 509.1a): the
/// source only, while its controller has cast an instant or a sorcery this turn. Same condition as Leapfrog's flying; a copy was not
/// cast (CR 707.10), so it does not count.
fn itself_while_you_cast_an_instant_or_sorcery(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
        && q.history().casts_by(q.state().obj(source).controller).any(|cast| cast.is(CardType::Instant) || cast.is(CardType::Sorcery))
}

/// Haunting Figment: "can't be blocked" (CR 509.1a) is given in layer 6 only while the condition holds; vigilance is a keyword from the
/// card data.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_cast_an_instant_or_sorcery,
        have_cant_be_blocked,
        "This creature can't be blocked as long as you've cast an instant or sorcery spell this turn.",
    )],
    ..oracle::HAUNTING_FIGMENT
};
