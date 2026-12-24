use cantrip_api::*;
use cantrip_mechanics::{convert, copy, more_than_meets_the_eye, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more creature tokens you control deal combat damage to a player" (CR 603.2c, 510.2): the damaged player is the
/// trigger's subject and the damage its data, added up over the tokens that dealt it at once (`sums_per_subject`).
fn creature_token_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if q.obj(*source).token => triggers::creature_you_control_deals_combat_damage_to_player_for_amount(q, me, event),
        _ => None,
    }
}

/// "Target instant or sorcery card with mana value equal to the damage dealt from their graveyard" (CR 115.1, 202.3).
fn instant_or_sorcery_worth_the_damage(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let (Target::Object(id), Target::Player(player)) = (t, q.event_subject()) else { return false };
    let chars = q.chars(id);
    q.obj(id).zone == Zone::graveyard(player)
        && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery))
        && q.mana_value(id) == q.event_data()[0]
}

/// "Exile target ... card ... Copy it. You may cast the copy without paying its mana cost. If you do, convert Soundwave" (CR 707.12,
/// 608.2c).
fn exile_copy_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    if copy::casts_a_copy_without_paying(g, item.controller, exiled)? {
        convert::convert_self(g, item)?;
    }
    Ok(())
}

/// "Whenever you cast a spell with an odd [or even] mana value" (CR 202.3): judged as it is cast, the X chosen for it counted (CR
/// 202.3e). Zero is even.
fn you_cast_with_parity<const PARITY: u32>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.mana_value(*spell) % 2 == PARITY => Fired::PLAIN,
        _ => None,
    }
}

/// "Convert Soundwave. If you do, create [the token]" (CR 608.2c): no token unless it was converted.
fn convert_for(g: &mut dyn Game, item: &StackItem, token: &'static CardDef) -> Result<(), Suspend> {
    if g.convert(item.object)? {
        tokens::create(g, item.controller, token, 1)?;
    }
    Ok(())
}

const LEGENDARY: Supertypes = Supertypes { basic: false, legendary: true, snow: false, world: false };

pub static RAVAGE: CardDef = CardDef {
    name: "Ravage",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    supertypes: LEGENDARY,
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Robot]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Menace, Keyword::Deathtouch]),
    ..CardDef::BLANK
};

pub static LASERBEAK: CardDef = CardDef {
    name: "Laserbeak",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Blue)),
    supertypes: LEGENDARY,
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Robot]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Hexproof]),
    ..CardDef::BLANK
};

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_with_parity::<1>),
            |g, item| convert_for(g, item, &RAVAGE),
            "Whenever you cast a spell with an odd mana value, convert Soundwave. If you do, create Ravage, a legendary 3/3 black Robot artifact creature token with menace and deathtouch.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_with_parity::<0>),
            |g, item| convert_for(g, item, &LASERBEAK),
            "Whenever you cast a spell with an even mana value, convert Soundwave. If you do, create Laserbeak, a legendary 2/2 blue Robot artifact creature token with flying and hexproof.",
        ),
    ],
    ..oracle::SOUNDWAVE_SUPERIOR_CAPTAIN
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{2}{W}{U}{B}"), "More Than Meets the Eye {2}{W}{U}{B} (You may cast this card converted for {2}{W}{U}{B}.)")],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_token_deals_combat_damage),
        exile_copy_and_cast,
        "Whenever one or more creature tokens you control deal combat damage to a player, exile target instant or sorcery card with mana value equal to the damage dealt from their graveyard. Copy it. You may cast the copy without paying its mana cost. If you do, convert Soundwave.",
    )
    .targets(&[target(instant_or_sorcery_worth_the_damage)])
    .sums_per_subject()],
    back: Some(&BACK),
    ..oracle::SOUNDWAVE_SONIC_SPY
};

pub static EXTRA: &[&CardDef] = &[&RAVAGE, &LASERBEAK];
