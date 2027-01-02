use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens};
use cantrip_oracle as oracle;

/// The 2/2 white Fox creature token with vigilance (CR 111.4).
pub static FOX: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    ..token!(Fox)
};

/// The 1/2 blue Moonfolk creature token with flying (CR 111.4).
pub static MOONFOLK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Moonfolk)
};

/// The 1/1 black Rat creature token with lifelink (CR 111.4).
pub static RAT_WITH_LIFELINK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Lifelink]),
    ..token!(Rat)
};

/// "Whenever another nontoken permanent you control leaves the battlefield" (CR 603.6c, 603.10a), looked back on: a permanent
/// other than Genku, no token, under the controller it last had, wherever it went. Permanents leaving together trigger once
/// each, and Genku leaving with them still sees them (the ruling).
fn another_nontoken_permanent_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if *old != me.source && from.is(ZoneKind::Battlefield) && !q.obj(*old).token && q.obj(*old).controller == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Choose one that hasn't been chosen this turn" (CR 700.2): a mode chosen earlier this turn for this Genku's ability is not
/// offered, and with all three chosen the ability is removed from the stack (CR 603.3c).
static MODAL: ModalDef = modes(&[
    mode(|g, item| tokens::create(g, item.controller, &FOX, 1).map(drop), "2/2 white Fox with vigilance."),
    mode(|g, item| tokens::create(g, item.controller, &MOONFOLK, 1).map(drop), "1/2 blue Moonfolk with flying."),
    mode(|g, item| tokens::create(g, item.controller, &RAT_WITH_LIFELINK, 1).map(drop), "1/1 black Rat with lifelink."),
])
.allowed(history::mode_not_chosen_this_turn);

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_triggered(
            when_asked(EventMask::ZONE_CHANGE, another_nontoken_permanent_you_control_leaves),
            &MODAL,
            "Whenever another nontoken permanent you control leaves the battlefield, choose one that hasn't been chosen this turn. Create a creature token with those characteristics.",
        ),
        ability(
            cost("{3}{W}{U}"),
            effects::plus_one_counter_on_each_creature_you_control,
            "{3}{W}{U}: Put a +1/+1 counter on each creature you control.",
        ),
    ],
    ..oracle::GENKU_FUTURE_SHAPER
};

pub static EXTRA: &[&CardDef] = &[&FOX, &MOONFOLK, &RAT_WITH_LIFELINK];
