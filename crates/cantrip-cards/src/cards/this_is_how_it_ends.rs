use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, targets, villainous};
use cantrip_oracle as oracle;

const LOSE_5_LIFE: u8 = 0;
const SHUFFLE_ANOTHER: u8 = 1;

/// "Target creature's owner shuffles it into their library, then faces a villainous choice - They lose 5 life, or they shuffle another
/// creature they own into their library." (CR 701.24a, 701.55): the owner, not the controller, does both. Either option may be chosen,
/// the second also by a player who owns no other creature on the battlefield, who then does nothing (CR 701.55b). The other creature is
/// of that player's choice and may be under anyone's control.
fn shuffle_it_in_then_a_villainous_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(target).owner;
    library::shuffle_first_target_in(g, item)?;
    g.end_sentence();
    let card = item.ability.card;
    let options = [Label::Card(card, LOSE_5_LIFE), Label::Card(card, SHUFFLE_ANOTHER)];
    villainous::each_faces_a_choice(g, item, &[owner], options, |g, player, chosen| {
        if chosen == LOSE_5_LIFE {
            g.lose_life(player, 5);
            return Ok(());
        }
        let others: Vec<ObjectId> =
            g.state().battlefield().iter().copied().filter(|&id| id != target && g.obj(id).owner == player && g.chars(id).is(CardType::Creature)).collect();
        let rule = select::Selection::of(select::exactly(1), &[select::CREATURE]).called("creature you own");
        let creature = choose::select(g, player, item.object, Purpose::Choose, others, rule)?;
        if !creature.is_empty() {
            g.put_into_library(&creature, LibraryPlace::ShuffledIn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], shuffle_it_in_then_a_villainous_choice),
    labels: &["Lose 5 life", "Shuffle another creature you own into your library"],
    ..oracle::THIS_IS_HOW_IT_ENDS
};
