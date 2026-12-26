use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, tokens, top_of_library};
use cantrip_oracle as oracle;

/// "+2: Up to one target legendary creature gains vigilance, lifelink, and indestructible until your next turn." (CR 611.2, 613.1f).
fn grant_keywords(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        let keywords = Keywords::of(&[Keyword::Vigilance, Keyword::Lifelink, Keyword::Indestructible]);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(keywords), Duration::UntilNextTurnOf(item.controller));
    }
    Ok(())
}

/// "−3: Reveal the top four cards of your library. Put any number of legendary cards from among them into your hand and the rest into
/// your graveyard. Create a Treasure token for each card put into your graveyard this way." A card that something put elsewhere instead
/// (CR 614.1a) isn't counted.
fn reveal_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = top_of_library(g, you, 4);
    if cards.is_empty() {
        return Ok(());
    }
    g.reveal(you, &cards);
    let rule = select::cards(select::ANY_NUMBER).with(select::LEGENDARY);
    let kept = choose::select(g, you, item.object, Purpose::PutIntoHand, cards.clone(), rule)?;
    let rest: Vec<ObjectId> = cards.into_iter().filter(|card| !kept.contains(card)).collect();
    let mut put = Vec::new();
    g.settle_once(&mut |g| {
        g.return_to_hand_revealed(&kept);
        put = g.put_into_graveyard(&rest);
    });
    let binned = put.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard)).count() as u32;
    tokens::create_by_rule(g, you, &tokens::TREASURE, binned, false)?;
    Ok(())
}

/// "−11: Gain control of all nonland permanents until end of turn. Untap them. They gain haste until end of turn." Your own are untapped
/// and gain haste too; the set is fixed as the ability resolves (CR 611.2c).
fn take_everything(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    effects::gain_control_untap_and_haste_until_end_of_turn(g, item, &permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), grant_keywords, "+2: Up to one target legendary creature gains vigilance, lifelink, and indestructible until your next turn.")
            .targets(&[targets::LEGENDARY_CREATURE.optional()]),
        ability(
            loyalty(-3),
            reveal_four,
            "\u{2212}3: Reveal the top four cards of your library. Put any number of legendary cards from among them into your hand and the rest into your graveyard. Create a Treasure token for each card put into your graveyard this way.",
        ),
        ability(loyalty(-11), take_everything, "\u{2212}11: Gain control of all nonland permanents until end of turn. Untap them. They gain haste until end of turn."),
    ],
    ..oracle::DIHADA_BINDER_OF_WILLS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
