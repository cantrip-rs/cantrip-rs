use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. You may put an Aura or Equipment card from among them onto the battlefield. If an
/// Equipment is put onto the battlefield this way, you may attach it to a creature you control. Put the rest of those cards on
/// the bottom of your library in a random order." (CR 401.4, 303.4f, 608.2c): only a card that could be put there is offered,
/// so an Aura with nothing it could enchant is no choice (the ruling); the Aura chooses what it enchants as it enters, not
/// targeting. The Equipment is attached before the rest go to the bottom. Aura and Equipment are words of the text (CR 612.2).
fn put_an_aura_or_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let words = g.words(item.object);
    let (aura, equipment) = (words.subtype(Subtype::Aura), words.subtype(Subtype::Equipment));
    // Asked before the look, of the same cards: whether one could be put there needs the game, not just a query.
    let mut eligible = Vec::new();
    for card in top_of_library(g, you, 6) {
        let chars = g.chars(card);
        if (chars.has_subtype(aura) || chars.has_subtype(equipment)) && g.could_enter(card, you) {
            eligible.push(card);
        }
    }
    let wanted = |_: &dyn Query, card: ObjectId| eligible.contains(&card);
    library::look_at_top_onto_battlefield_then(g, you, item.object, 6, 1, "Aura or Equipment", wanted, None, false, library::Rest::BottomRandom, |g, arrived| {
        for &entered in arrived {
            if !g.is_on_battlefield(entered) || !g.chars(entered).has_subtype(equipment) {
                continue;
            }
            let hosts: Vec<ObjectId> =
                g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.can_attach(entered, id)).collect();
            if !hosts.is_empty() {
                let rule = select::cards(select::up_to(1)).called("creature");
                if let Some(&host) = choose::select(g, you, item.object, Purpose::Attach, hosts, rule)?.first() {
                    g.attach(entered, host);
                }
            }
        }
        Ok(())
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        put_an_aura_or_equipment,
        "Whenever this creature attacks, look at the top six cards of your library. You may put an Aura or Equipment card from among them onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control. Put the rest of those cards on the bottom of your library in a random order.",
    )],
    ..oracle::ARMORED_SKYHUNTER
};
