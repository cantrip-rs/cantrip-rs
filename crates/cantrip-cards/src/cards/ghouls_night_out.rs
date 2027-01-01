use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "They're black Zombies in addition to their other colors and types and they gain decayed." (CR 105.3, 205.1b, 611.2e,
/// 702.147a): what each enters as, for as long as it stays the object it is. One that isn't a creature gets no creature type
/// (CR 205.1b) but still gains decayed.
static AS_A_DECAYED_BLACK_ZOMBIE: EntersAs = EntersAs {
    subtypes: &[Subtype::Zombie],
    adds_colors: ColorSet::of(Color::Black),
    keywords: Keywords::of(&[Keyword::Decayed]),
    ..EntersAs::NONE
};

/// "For each player, choose a creature card in that player's graveyard. Put those cards onto the battlefield under your
/// control." (CR 101.4, 608.2d, 110.2a): you choose as this resolves, without targeting, one card for each player with a creature
/// card there, in turn order from you; then they all enter at once.
fn raise_a_creature_of_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let players: Vec<PlayerId> = g.state().turn_order_from(you).collect();
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    for player in players {
        let among: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        if among.is_empty() {
            continue;
        }
        let picked = choose::select_whether_or_not_it_can_enter(g, you, item.object, Purpose::PutOntoBattlefield, among, select::creature_cards(select::exactly(1)))?;
        chosen.extend(picked.into_iter().map(|card| (card, you)));
    }
    g.put_all_onto_battlefield_becoming(&chosen, item, &AS_A_DECAYED_BLACK_ZOMBIE, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], raise_a_creature_of_each_player), ..oracle::GHOULS_NIGHT_OUT };
