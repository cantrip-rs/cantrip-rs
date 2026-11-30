use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, mana};
use cantrip_oracle as oracle;

/// "Any number of permanent cards" (CR 608.2d: none, some or all).
const PERMANENT_CARDS: Selection = Selection::of(select::ANY_NUMBER, &[select::PERMANENT_CARD]).called("permanent");

/// "Put any number of permanent cards from your hand onto the battlefield." Chosen as it resolves, and put there together
/// (CR 101.4); an Aura chooses what it enchants as it enters (CR 303.4f). The choice is over the whole hand, asked
/// whenever it holds a card, so being asked tells the other players nothing of what is in it (CR 400.2); a hand with no
/// permanent card offers nothing to choose.
fn put_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, hand, PERMANENT_CARDS)?;
    let moves: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|c| (c, item.controller)).collect();
    g.put_all_onto_battlefield(&moves)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, mana::current_power_of_one_color().only_for(ManaRestriction::ABILITIES), "{T}: Add X mana of any one color, where X is Redshift's power. Spend this mana only to activate abilities."),
        ability(cost("{10}{R}{G}"), put_permanents, "Exhaust \u{2014} {10}{R}{G}: Put any number of permanent cards from your hand onto the battlefield. (Activate each exhaust ability only once.)")
            .exhaust(),
    ],
    ..oracle::REDSHIFT_ROCKETEER_CHIEF
};
