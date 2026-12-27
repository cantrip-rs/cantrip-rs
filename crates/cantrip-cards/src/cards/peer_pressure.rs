use cantrip_api::*;
use cantrip_mechanics::chosen_type;
use cantrip_oracle as oracle;

/// "Choose a creature type. If you control more creatures of that type than each other player, you gain control of all creatures of
/// that type." (CR 608.2c-d, 611.2a, 611.2c): a tie with any player is not more. All of them change hands at once, with no end.
fn peer_pressure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    g.end_sentence();
    let of_type: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.has_subtype(chosen)
        })
        .collect();
    let count = |player: PlayerId| of_type.iter().filter(|&&id| g.controller(id) == player).count();
    if g.state().apnap().filter(|&player| player != you).all(|player| count(you) > count(player)) {
        g.gain_control_of_all(item.object, &of_type, you, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], peer_pressure), ..oracle::PEER_PRESSURE };
