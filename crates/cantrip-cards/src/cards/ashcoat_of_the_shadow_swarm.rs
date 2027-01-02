use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, select, triggers};
use cantrip_oracle as oracle;

static MILL_FOUR: Question =
    Question::new("Mill", "mill four cards?", "If you do, return up to two Rat creature cards from your graveyard to your hand", "Mill four", "Don't mill");

/// "Other Rats you control get +X/+X until end of turn, where X is the number of Rats you control." (CR 608.2h, 611.2c): X and
/// the Rats that get it are fixed as the ability resolves (ruling 2022-12-02); this creature counts if it is a Rat.
fn other_rats_get_one_per_rat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rat = g.words(item.object).subtype(Subtype::Rat);
    let x = permanents_with_subtype_you_control(g, item.controller, rat) as i32;
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).has_subtype(rat)).collect();
    instruction(g, |g| {
        for id in others {
            cantrip_mechanics::pump(g, item.object, id, x, x);
        }
    });
    Ok(())
}

/// "You may mill four cards. If you do, return up to two Rat creature cards from your graveyard to your hand." (CR 701.17a-b,
/// 608.2d): not offered with fewer than four cards to mill; the cards, those just milled among them, are chosen as this
/// resolves (ruling 2022-12-02), not targeted, and return together.
fn may_mill_four_and_return_rats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may_mill(g, item, 4, &MILL_FOUR)? {
        return Ok(());
    }
    g.mill(item.controller, 4);
    g.end_sentence();
    let rule = select::creature_cards(select::up_to(2)).with(select::subtype_card(Subtype::Rat));
    let mut graveyard: Vec<ObjectId> = g.state().graveyard_cards(item.controller).collect();
    graveyard.reverse();
    let taken = cantrip_mechanics::choose::select(g, item.controller, item.object, Purpose::PutIntoHand, graveyard, rule)?;
    g.return_to_hand(&taken);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS_OR_BLOCKS,
            other_rats_get_one_per_rat,
            "Whenever Ashcoat attacks or blocks, other Rats you control get +X/+X until end of turn, where X is the number of Rats you control.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            may_mill_four_and_return_rats,
            "At the beginning of your end step, you may mill four cards. If you do, return up to two Rat creature cards from your graveyard to your hand.",
        ),
    ],
    ..oracle::ASHCOAT_OF_THE_SHADOW_SWARM
};
