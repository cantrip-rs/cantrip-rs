use cantrip_api::*;
use cantrip_mechanics::{choose, discard_chosen, effects, players, select, targets};
use cantrip_oracle as oracle;

/// The places in `labels` of the two ways the target player has.
const PUT_ON_TOP: u8 = 0;
const DISCARD: u8 = 1;

/// "Target player discards a card unless they put a card from their hand on top of their library. If that player discards a card
/// this way, this creature deals 1 damage to each creature and each player" (CR 118.12a, 701.9b): the target chooses between
/// the two as the ability resolves (CR 608.2d), then the card. With an empty hand they can do neither, and a
/// player who can't be made to discard (CR 101.2) discards nothing: no damage is dealt.
fn discard_unless_put_on_top_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    if hand.is_empty() {
        return Ok(());
    }
    let card = g.obj(item.object).card;
    let ways = vec![Label::Card(card, PUT_ON_TOP), Label::Card(card, DISCARD)];
    if players::unannounced(g, |g| choose::one_of(g, player, item.object, ways))? == PUT_ON_TOP {
        let on_top = choose::select(g, player, item.object, Purpose::PutOnTop, hand, select::CARD)?;
        g.put_into_library(&on_top, LibraryPlace::Top);
        return Ok(());
    }
    if !discard_chosen(g, player, item.object, 1)?.is_empty() {
        effects::damage_each_creature_and_player_n(g, item, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}{B}").and(TAP),
        discard_unless_put_on_top_then_damage,
        "{1}{B}{B}, {T}: Target player discards a card unless they put a card from their hand on top of their library. If that player discards a card this way, this creature deals 1 damage to each creature and each player. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    labels: &["Put a card from hand on top", "Discard a card"],
    ..oracle::TAINTED_SPECTER
};
