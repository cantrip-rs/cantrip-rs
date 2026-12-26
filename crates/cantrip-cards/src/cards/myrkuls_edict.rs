use cantrip_api::*;
use cantrip_mechanics::{choose, effects, greatest_power, sacrifice_chosen};
use cantrip_oracle as oracle;

/// "Roll a d20. 1—9 Choose an opponent. That player sacrifices a creature of their choice. 10—19 Each opponent sacrifices a creature
/// of their choice. 20 Each opponent sacrifices a creature with the greatest power among creatures that player controls." The roll is
/// the controller's (CR 706.2). The opponent of 1—9 is chosen, not targeted (CR 608.2d), so a lone opponent is the one chosen; each
/// opponent of 10—19 chooses in turn order (CR 101.4), and each of 20 takes a creature tied for the greatest power.
fn myrkuls_edict(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => {
            let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
            if let Some(chosen) = choose::player(g, item.controller, item.object, opponents, "is the chosen opponent", 1)? {
                sacrifice_chosen(g, chosen, item.object, 1, |chars| chars.is(CardType::Creature))?;
            }
            Ok(())
        }
        10..=19 => effects::each_opponent_sacrifices_creatures::<1>(g, item),
        20 => {
            let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
            greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &opponents).map(|_| ())
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], myrkuls_edict), ..oracle::MYRKULS_EDICT };
