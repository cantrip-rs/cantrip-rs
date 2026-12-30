use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("TakeBookBurning", "have Book Burning deal 6 damage to you?", "", "Take 6 damage", "Don't").no_default();

/// "Any player may have Book Burning deal 6 damage to them. If no one does, target player mills six cards." (CR 101.4, 701.17a):
/// every player is asked, in turn order from the active player, and takes the damage as soon as they say yes.
fn any_player_may_take_6_damage_or_target_player_mills_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut anyone_took_it = false;
    let take_6 = |g: &mut dyn Game, player: PlayerId| {
        let takes = effects::ask_may(g, player, item.object, Purpose::Ask(&ASK))?;
        if takes {
            g.damage_together(&[(item.object, Target::Player(player), 6)]);
            anyone_took_it = true;
        }
        Ok(takes)
    };
    effects::any_player_may(g, item, take_6, |_, _| Ok(()))?;
    g.end_sentence();
    if !anyone_took_it {
        effects::target_player_mills::<6>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], any_player_may_take_6_damage_or_target_player_mills_six),
    ..oracle::BOOK_BURNING
};
