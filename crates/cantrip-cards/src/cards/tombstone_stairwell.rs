use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, triggers};
use cantrip_oracle as oracle;

/// The 2/2 black Zombie creature token with haste named Tombspawn (CR 111.4).
pub static TOMBSPAWN: CardDef = CardDef {
    name: "Tombspawn",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Zombie]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..CardDef::BLANK
};

/// Where the ability that creates the tokens is in `abilities`: what "created with this enchantment" is linked to (CR 607.2c).
const CREATES: u8 = 1;

fn on_the_battlefield(q: &dyn Query, asker: &Asker) -> bool {
    q.state().battlefield().contains(&asker.source)
}

/// "Each player creates a 2/2 black Zombie creature token with haste named Tombspawn for each creature card in their graveyard"
/// (CR 111.2): all of them at once.
fn each_player_creates_tombspawn(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let token = g.card_id(&TOMBSPAWN);
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut tokens = Vec::new();
    for player in players {
        let creatures = g.state().graveyard_cards(player).filter(|&card| g.chars(card).is(CardType::Creature)).count();
        tokens.extend(std::iter::repeat_n((token, player), creatures));
    }
    g.create_tokens_together(&tokens)?;
    Ok(())
}

/// "At the beginning of each end step and when this enchantment leaves the battlefield" (CR 513.1, 603.6c).
fn an_end_step_or_this_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::End, .. } => Fired::PLAIN,
        _ => triggers::this_leaves(q, me.source, event),
    }
}

/// "Destroy all tokens created with this enchantment. They can't be regenerated." (CR 607.2c, 701.8a): whoever controls them and
/// whatever they are by now.
fn destroy_its_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = g.linked_to(&g.item_asker(item, item.controller));
    let creator = AbilityRef { card: g.card_id(&CARD), index: CREATES };
    let tokens: Vec<ObjectId> = g.history().tokens_created_by(by, creator).filter(|id| g.state().battlefield().contains(id)).collect();
    g.destroy_all_no_regen(&tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}{B}")),
            "Cumulative upkeep {1}{B} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::EACH_UPKEEP, each_player_creates_tombspawn, "At the beginning of each upkeep, if this enchantment is on the battlefield, each player creates a 2/2 black Zombie creature token with haste named Tombspawn for each creature card in their graveyard.").condition(on_the_battlefield),
        triggered(
            when_asked(EventMask(EventMask::STEP_BEGAN.0 | EventMask::ZONE_CHANGE.0), an_end_step_or_this_leaves),
            destroy_its_tokens,
            "At the beginning of each end step and when this enchantment leaves the battlefield, destroy all tokens created with this enchantment. They can't be regenerated.",
        ),
    ],
    ..oracle::TOMBSTONE_STAIRWELL
};

pub static EXTRA: &[&CardDef] = &[&TOMBSPAWN];
