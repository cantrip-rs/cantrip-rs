use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "The creature is a Vampire in addition to its other types." (CR 205.1b, 611.2e, 614.12): what it enters as, read through
/// the text (CR 612.2), for as long as it stays the object it is (its ruling).
static AS_A_VAMPIRE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Vampire], ..EntersAs::NONE };

/// "Defending player chooses a nonlegendary creature card in your graveyard. You return that card to the battlefield with an
/// additional +1/+1 counter on it." (CR 508.5, 608.2d, 122.6): the player Drana attacks, or whose planeswalker or battle it
/// attacks, or whoever chooses for them once they have left the game (CR 800.4g). A card that can't be put onto the battlefield
/// under your control can't be chosen (CR 608.2d), whoever chooses it.
fn defending_player_chooses_a_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let mut eligible = Vec::new();
    for card in graveyard {
        let chars = g.chars(card);
        if chars.is(CardType::Creature) && !chars.supertypes.legendary && g.could_enter(card, you) {
            eligible.push(card);
        }
    }
    if eligible.is_empty() {
        return Ok(());
    }
    let rule = select::creature_cards(select::exactly(1)).called("nonlegendary creature");
    let Answer::Cards(chosen) = g.ask(defender, choose::select_question(item.object, Purpose::PutOntoBattlefield, eligible, rule))? else { return Ok(()) };
    let Some(&card) = chosen.first() else { return Ok(()) };
    g.put_all_onto_battlefield_becoming(&[(card, you)], item, &AS_A_VAMPIRE_TOO, &[(CounterKind::PlusOne, 1)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        defending_player_chooses_a_creature_card,
        "Whenever Drana attacks, defending player chooses a nonlegendary creature card in your graveyard. You return that card to the battlefield with an additional +1/+1 counter on it. The creature is a Vampire in addition to its other types.",
    )],
    ..oracle::DRANA_THE_LAST_BLOODCHIEF
};
