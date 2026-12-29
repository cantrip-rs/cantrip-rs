use cantrip_api::*;
use cantrip_mechanics::{prevention, replacements};
use cantrip_oracle as oracle;


/// "... instead put that many +1/+1 counters on Szadek and that player mills that many cards" (CR 614.6, 122.1, 701.17a), both in place of
/// the damage.
fn counters_and_mill(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let mut instead = prevention::put_that_many_plus_one_counters_on_this(g, asker, damage);
    instead.extend(replacements::that_player_mills_instead(g, asker, damage));
    instead
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::this_would_deal_combat_damage_to_a_player,
        replacements::damage_is_not_dealt,
        "puts that many +1/+1 counters on Szadek and that player mills that many cards instead",
    )
    .then(counters_and_mill)],
    ..oracle::SZADEK_LORD_OF_SECRETS
};
