use cantrip_api::*;
use cantrip_mechanics::{choose, each_of_players_sacrifices, lands, select};
use cantrip_oracle as oracle;

/// "For each player, choose friend or foe. Each friend searches their library for a land card, puts it onto the battlefield
/// tapped, then shuffles. Each foe sacrifices an artifact or enchantment of their choice." (CR 608.2d, 101.4): you choose
/// your friends as the spell resolves, every other player being a foe; the friends search in turn order and their lands
/// enter together, then the foes choose in turn order and sacrifice together (the rulings).
fn whim(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<Target> = g.state().apnap().map(Target::Player).collect();
    let friends = choose::any_number_of_targets(g, item.controller, item.object, players, "Choose your friends; every other player is a foe")?;
    let searchers: Vec<(PlayerId, u32)> = friends.iter().filter_map(|friend| friend.player()).map(|p| (p, 1)).collect();
    lands::each_searches_together(g, &searchers, item.object, true, |n| select::land_cards(select::up_to(n)))?;
    g.end_sentence();
    let foes: Vec<PlayerId> = g.state().apnap().filter(|&p| !friends.contains(&Target::Player(p))).collect();
    each_of_players_sacrifices(g, &foes, item.object, 1, |q, id| {
        let chars = q.chars(id);
        chars.is(CardType::Artifact) || chars.is(CardType::Enchantment)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], whim), ..oracle::PIRS_WHIM };
