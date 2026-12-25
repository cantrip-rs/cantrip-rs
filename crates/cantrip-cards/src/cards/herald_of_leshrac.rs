use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, statics, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each land you control but don't own" (CR 613.4c, 108.3).
fn plus_1_1_for_each_land_you_dont_own(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let borrowed = |id: ObjectId| q.controller(id) == you && q.state().obj(id).owner != you && q.chars(id).is(CardType::Land);
    let n = q.state().battlefield().iter().filter(|&&id| borrowed(id)).count() as i32;
    chars.power = chars.power.map(|power| power + n);
    chars.toughness = chars.toughness.map(|toughness| toughness + n);
}

/// "Each player gains control of each land they own that you control" (CR 101.4, 108.3): for good, whatever gave you the land.
fn return_the_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    instruction(g, |g| {
        for player in players {
            let owned: Vec<ObjectId> = lands.iter().copied().filter(|&id| g.obj(id).owner == player).collect();
            g.gain_control_of_all(item.object, &owned, player, Duration::Indefinite);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::GainControlOfALandYouDontControl,
            "Cumulative upkeep—Gain control of a land you don't control. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::THIS_LEAVES, return_the_lands, "When this creature leaves the battlefield, each player gains control of each land they own that you control."),
    ],
    statics: &[static_ability(Layer::PtModify, statics::itself, plus_1_1_for_each_land_you_dont_own, "This creature gets +1/+1 for each land you control but don't own.")],
    ..oracle::HERALD_OF_LESHRAC
};
