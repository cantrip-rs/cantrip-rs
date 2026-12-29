use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "They mill two cards and you get {E}{E}." (CR 701.17a, 107.14): the player dealt the damage mills.
fn that_player_mills_two_and_you_get_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.mill(player, 2);
    }
    effects::you_get_energy::<2>(g, item)
}

/// "Choose target creature card in a graveyard. Exile it with a brain counter on it." (CR 701.13a, 122.1): a card something sent
/// elsewhere gets no counter.
fn exile_it_with_a_brain_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        let exiled = g.exile(card);
        if g.obj(exiled).zone.is(ZoneKind::Exile) {
            g.add_counters(exiled, CounterKind::Brain, 1);
        }
    }
    Ok(())
}

/// "Rex has all activated abilities of all cards in exile with brain counters on them." (CR 604.1, 613.1f): whoever owns the card and
/// whatever put the counter there, as exile has it now (CR 611.3a). Each is Rex's own as written, so "this creature" means him.
fn abilities_of_the_brains(view: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let s = view.state();
    let cards: Vec<(ObjectId, CardId)> = s
        .seats()
        .flat_map(|player| s.zone(Zone::exile(player)).iter().copied())
        .filter(|&id| s.obj(id).counters(CounterKind::Brain) > 0)
        .map(|id| (id, view.chars(id).card))
        .collect();
    statics::grant_activated_abilities_from(view, &cards, chars);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        abilities_of_the_brains,
        "Rex has all activated abilities of all cards in exile with brain counters on them.",
    )],
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_mills_two_and_you_get_two_energy,
            "Whenever Rex deals combat damage to a player, they mill two cards and you get {E}{E} (two energy counters).",
        ),
        ability(
            Cost::pay_energy(2),
            exile_it_with_a_brain_counter,
            "Pay {E}{E}: Choose target creature card in a graveyard. Exile it with a brain counter on it. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::REX_CYBER_HOUND
};
