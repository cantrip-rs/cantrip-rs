//! What the AI player pays with (`cantrip_ai::pay::pay`): the mana abilities it taps for a cost, from a scenario's
//! position. A land whose abilities name no mana of their own (each of Plateau's two "{T}: Add {R}" and "{T}: Add {W}")
//! is judged by what its ability adds, and the colored symbols owed are matched to sources first, so that a dual land is
//! not tapped for the color the basic land beside it could pay.

use cantrip_ai::pay;
use cantrip_engine::*;
use cantrip_script::GameScript;

const SCRIPT: &str = "\
[Bot1 Deck]
Plateau
Mountain
Hardened Academic
Mountain
Mountain
Mountain
Mountain
Mountain
Mountain
Mountain

[Bot2 Deck]
Island x10

[Actions]
Bot1.Hand.Plateau.Play
[T3 Bot1.Main1]
Bot1.Hand.Mountain.Play
";

/// Pays for the spell `pay` is asked to, answer by answer: whether the spell got onto the stack.
fn cast_and_pay(game: &mut Game, spell: &str) -> bool {
    let request = game.pending().cloned().expect("a request");
    let RequestKind::Priority { options } = &request.kind else {
        panic!("not priority: {request:?}")
    };
    let cast = options
        .iter()
        .find(|o| {
            o.kind == ActionKind::CastSpell && o.source.is_some_and(|s| game.name(s) == spell)
        })
        .expect("the spell is offered");
    game.answer(request.id, request.player, Answer::Act(Action::of(cast)))
        .expect("the cast is taken");
    for _ in 0..20 {
        let Some(request) = game.pending().cloned() else {
            return false;
        };
        match &request.kind {
            RequestKind::PayCosts { .. } => {
                let answer = pay::pay(game, &request, None).expect("pay answers the payment");
                if let Answer::Act(a) = &answer {
                    assert_ne!(
                        a.kind,
                        ActionKind::CancelCasting,
                        "the payment was cancelled"
                    );
                }
                game.answer(request.id, request.player, answer)
                    .expect("the payment is taken");
            }
            _ => {
                return game
                    .state
                    .stack
                    .iter()
                    .any(|item| game.name(item.object) == spell);
            }
        }
    }
    false
}

/// `cast_and_pay` with `follow` as what the plan wants to pay for next (`pay::FollowUps`).
fn cast_and_pay_planning(game: &mut Game, spell: &str, follow: &[(ManaCost, f32)]) -> bool {
    let player = game.pending().expect("a request").player;
    pay::with_follow_ups(player, follow, || cast_and_pay(game, spell))
}

/// The game a script (named `name`) plays to.
fn played(script: &str, name: &str) -> Game {
    let script = GameScript::parse(script, name).unwrap();
    cantrip_script::run(&script).unwrap_or_else(|f| panic!("{f:?}")).game
}

/// Whether Bot1's permanent `name` (its first copy) is tapped.
fn tapped(game: &Game, name: &str) -> bool {
    let id = *game
        .state
        .battlefield()
        .iter()
        .find(|&&id| game.name(id) == name)
        .unwrap_or_else(|| panic!("{name} is not on the battlefield"));
    game.state.obj(id).tapped
}

/// How many of the permanents on the battlefield are named `name`.
fn on_battlefield(game: &Game, name: &str) -> usize {
    game.state.battlefield().iter().filter(|&&id| game.name(id) == name).count()
}

/// Gaea's Cradle adds {G} for each creature its controller has, a yield its ability does not state (CR 106.7): with Elvish
/// Mystic and Llanowar Elves it adds {G}{G}, all that pays Sylvan Caryatid's {1}{G} (the summoning-sick Elves can't tap,
/// and Elvish Mystic alone is one mana). The autotapper judges it by what the engine works out it adds, and pays.
#[test]
fn gaeas_cradle_is_judged_by_what_it_adds_now() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Elvish Mystic
Llanowar Elves
Gaea's Cradle
Sylvan Caryatid
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Elvish Mystic.Cast
[T3 Bot1.Main1]
Bot1.Hand.Gaea's Cradle.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
",
        "pay-gaeas-cradle",
    );
    assert!(cast_and_pay(&mut game, "Sylvan Caryatid"), "Sylvan Caryatid was not paid for with Gaea's Cradle");
    assert!(tapped(&game, "Gaea's Cradle"), "Gaea's Cradle paid");
    assert!(!tapped(&game, "Elvish Mystic"), "Gaea's Cradle's two mana paid it all: Elvish Mystic was not needed");
}

/// Phyrexian Tower's "{T}, Sacrifice a creature: Add {B}{B}" chooses its creature as it is activated (the engine takes it as
/// the activation's target): the only black mana for Dark Ritual, it is activated sacrificing the creature that costs the
/// least - Llanowar Elves, not Grizzly Bears.
#[test]
fn phyrexian_tower_sacrifices_the_cheapest_creature_where_nothing_else_pays() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Llanowar Elves
Phyrexian Tower
Grizzly Bears
Dark Ritual
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
[T3 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
Bot1.Battlefield.Forest.Activate
Bot1.Battlefield.Llanowar Elves.Activate
Bot1.Hand.Grizzly Bears.Cast
",
        "pay-phyrexian-tower",
    );
    assert!(cast_and_pay(&mut game, "Dark Ritual"), "Dark Ritual was not paid for with Phyrexian Tower");
    assert!(tapped(&game, "Phyrexian Tower"), "Phyrexian Tower paid");
    assert_eq!(on_battlefield(&game, "Llanowar Elves"), 0, "Llanowar Elves was sacrificed");
    assert_eq!(on_battlefield(&game, "Grizzly Bears"), 1, "Grizzly Bears was kept");
}

/// Where plain lands pay, neither is touched: Phyrexian Tower sacrifices no creature for Dark Ritual's {B} that a Swamp
/// pays, and Gaea's Cradle (two creatures: {G}{G}) is not spent on a Llanowar Elves a Forest pays.
#[test]
fn plain_lands_pay_before_a_sacrifice_or_a_variable_yield() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Llanowar Elves
Swamp
Llanowar Elves
Phyrexian Tower
Gaea's Cradle
Dark Ritual
Llanowar Elves
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
[T3 Bot1.Main1]
Bot1.Hand.Swamp.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
[T5 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
[T7 Bot1.Main1]
Bot1.Hand.Gaea's Cradle.Play
",
        "pay-plain-lands-first",
    );
    assert!(cast_and_pay(&mut game, "Llanowar Elves"), "Llanowar Elves was not paid for");
    assert!(tapped(&game, "Forest"), "the Forest paid Llanowar Elves");
    assert!(!tapped(&game, "Gaea's Cradle"), "Gaea's Cradle's {{G}}{{G}} was not wasted on {{G}}");
    assert!(cast_and_pay(&mut game, "Dark Ritual"), "Dark Ritual was not paid for");
    assert!(tapped(&game, "Swamp"), "the Swamp paid Dark Ritual");
    assert!(!tapped(&game, "Phyrexian Tower"), "Phyrexian Tower was not activated");
    // The third Llanowar Elves is still on the stack beneath Dark Ritual.
    assert_eq!(on_battlefield(&game, "Llanowar Elves"), 2, "no creature was sacrificed");
}

/// A sacrifice is a last resort however many ways there are to pay: with seven Forests, a Swamp and Phyrexian Tower, Feral
/// Abomination's {5}{B} has more ways through the Tower's {B}{B} (one source fewer) than `payments` lists, and only those
/// keep the Swamp open for the {B} the plan wants next. Still the Swamp, the Tower's {C} or a Forest, and Forests pay it,
/// and Grizzly Bears is not sacrificed.
#[test]
fn a_sacrifice_is_a_last_resort_among_many_ways() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Forest
Grizzly Bears
Forest
Forest
Swamp
Feral Abomination
Forest
Forest
Forest
Phyrexian Tower
Forest x10

[Bot2 Deck]
Island x30

[Actions]
Bot1.Hand.Forest.Play
[T3 Bot1.Main1]
Bot1.Hand.Forest.Play
Bot1.Hand.Grizzly Bears.Cast
Bot1.Battlefield.Forest#1.Activate
Bot1.Battlefield.Forest#2.Activate
[T5 Bot1.Main1]
Bot1.Hand.Forest.Play
[T7 Bot1.Main1]
Bot1.Hand.Forest.Play
[T9 Bot1.Main1]
Bot1.Hand.Swamp.Play
[T11 Bot1.Main1]
Bot1.Hand.Forest.Play
[T13 Bot1.Main1]
Bot1.Hand.Forest.Play
[T15 Bot1.Main1]
Bot1.Hand.Forest.Play
[T17 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
",
        "pay-sacrifice-last-resort",
    );
    assert_eq!(on_battlefield(&game, "Forest"), 7);
    let black = ManaCost { symbols: [0, 0, 1, 0, 0, 0], ..ManaCost::ZERO };
    assert!(cast_and_pay_planning(&mut game, "Feral Abomination", &[(black, 1.0)]), "Feral Abomination was not paid for");
    assert_eq!(on_battlefield(&game, "Grizzly Bears"), 1, "Grizzly Bears was not sacrificed");
}

/// A permanent split in two sources (Phyrexian Tower's {C}, and its {B}{B} for a creature) is open only while neither is
/// used: two Forests pay for a second Grizzly Bears and keep the Tower's {B}{B} the plan wants next, where the Tower's {C}
/// and a Forest would leave nothing to make it.
#[test]
fn a_permanent_tapped_for_one_ability_keeps_none_of_its_other_open() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Forest
Grizzly Bears
Phyrexian Tower
Grizzly Bears
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
[T3 Bot1.Main1]
Bot1.Hand.Forest.Play
Bot1.Hand.Grizzly Bears.Cast
Bot1.Battlefield.Forest#1.Activate
Bot1.Battlefield.Forest#2.Activate
[T5 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
",
        "pay-split-source-left-open",
    );
    let two_black = ManaCost { symbols: [0, 0, 2, 0, 0, 0], ..ManaCost::ZERO };
    assert!(cast_and_pay_planning(&mut game, "Grizzly Bears", &[(two_black, 1.0)]), "Grizzly Bears was not paid for");
    assert!(!tapped(&game, "Phyrexian Tower"), "the Forests paid, and Phyrexian Tower stays open for {{B}}{{B}}");
}

#[test]
fn a_dual_land_and_a_basic_pay_both_colors() {
    let script = GameScript::parse(SCRIPT, "pay-plateau").unwrap();
    let mut game = cantrip_script::run(&script)
        .unwrap_or_else(|f| panic!("{f:?}"))
        .game;
    assert!(
        cast_and_pay(&mut game, "Hardened Academic"),
        "Hardened Academic was not paid for with Plateau and a Mountain"
    );
}

/// Farrelite Priest's "{1}: Add {W}" can be activated again once it has resolved (CR 605.3c), but fed the {W} it made it adds
/// nothing. White Knight's {W}{W} is owed with a Mox Ruby and a Mox Emerald to pay with: each Mox pays for one activation.
#[test]
fn a_converter_is_paid_for_with_mana_the_spell_has_no_use_for() {
    let mut game = played(
        "\
[Bot1 Deck]
Farrelite Priest
Black Lotus
Mox Ruby
Mox Emerald
White Knight
Plains x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: White)
Bot1.Hand.Farrelite Priest.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Mox Ruby.Cast
Bot1.Hand.Mox Emerald.Cast
[T3 Bot1.Main1]
",
        "pay-converter",
    );
    assert!(cast_and_pay(&mut game, "White Knight"), "White Knight was not paid for with Farrelite Priest's mana");
    assert!(tapped(&game, "Mox Ruby") && tapped(&game, "Mox Emerald"));
}

/// Prismite's "{2}: Add one mana of any color", its color chosen as it is activated: White Knight's {W}{W} takes four Moxen of
/// other colors, two for each activation, and the {W} the first one made pays for nothing but White Knight.
#[test]
fn a_converter_that_costs_two_keeps_what_it_made() {
    let mut game = played(
        "\
[Bot1 Deck]
Prismite
Mox Ruby
Mox Emerald
Mox Jet
Mox Sapphire
White Knight
Plains x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Mox Ruby.Cast
Bot1.Hand.Mox Emerald.Cast
Bot1.Hand.Mox Jet.Cast
Bot1.Hand.Mox Sapphire.Cast
Bot1.Hand.Prismite.Cast
Bot1.Battlefield.Mox Ruby.Activate
Bot1.Battlefield.Mox Emerald.Activate
Bot1.Pass
Bot2.Pass
[T3 Bot1.Main1]
",
        "pay-converter-of-two",
    );
    assert!(cast_and_pay(&mut game, "White Knight"), "White Knight was not paid for with Prismite's mana");
}

/// Azorius Signet's "{1}, {T}: Add {W}{U}" gets a payment further though it is paid for with mana the spell could use: a Plains
/// and it pay Temmet, Vizier of Naktamun's {W}{U}.
#[test]
fn a_signet_is_paid_for_with_mana_the_spell_could_use() {
    let mut game = played(
        "\
[Bot1 Deck]
Azorius Signet
Black Lotus
Temmet, Vizier of Naktamun
Mountain
Plains
Mountain x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: Red)
Bot1.Hand.Azorius Signet.Cast
Bot1.Hand.Plains.Play
[T3 Bot1.Main1]
",
        "pay-signet",
    );
    assert!(cast_and_pay(&mut game, "Temmet, Vizier of Naktamun"), "Temmet was not paid for");
    assert!(tapped(&game, "Azorius Signet"), "only Azorius Signet adds {{U}}");
}

/// Takes the `kind` of option the pending priority or payment offers for `name`, with `color` for its mana and the first
/// targets it can have.
fn act(game: &mut Game, kind: ActionKind, name: &str, color: Option<Color>) {
    let request = game.pending().cloned().expect("a request");
    let (RequestKind::Priority { options } | RequestKind::PayCosts { options, .. }) = &request.kind else { panic!("{request:?}") };
    let option = options.iter().find(|o| o.kind == kind && o.source.is_some_and(|s| game.name(s) == name)).expect("offered");
    let targets = option.target_candidates.iter().copied().take(option.targets_required as usize).collect();
    let action = Action { color, targets, ..Action::of(option) };
    game.answer(request.id, request.player, Answer::Act(action)).expect("taken");
}

/// Mana Leak's {3} asked with one {W} in the pool, a payment whose question is its own (`RequestKind::UnlessPays`): two Moxen
/// pay the rest, and Farrelite Priest beside them adds nothing to it.
#[test]
fn a_converter_adds_nothing_to_an_unless_payment() {
    let mut game = played(
        "\
[Bot1 Deck]
Farrelite Priest
Black Lotus
Black Lotus
White Knight
Mox Ruby
Mox Emerald
Plains x10

[Bot2 Deck]
Island
Mox Sapphire
Mana Leak
Island x15

[Actions]
Bot1.Hand.Black Lotus#1.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: White)
Bot1.Hand.Farrelite Priest.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Mox Ruby.Cast
Bot1.Hand.Mox Emerald.Cast
[T2 Bot2.Main1]
Bot2.Hand.Island.Play
Bot2.Hand.Mox Sapphire.Cast
[T3 Bot1.Main1]
Bot1.Hand.Black Lotus.Cast
",
        "pay-mana-leak",
    );
    let pass = |game: &mut Game| {
        let request = game.pending().cloned().expect("priority");
        game.answer(request.id, request.player, Answer::Pass).expect("passed");
    };
    // Pays what is asked for as long as a payment is: how many answers it took.
    let pay_all = |game: &mut Game| {
        let mut answers = 0;
        while let Some(request) =
            game.pending().cloned().filter(|r| matches!(r.kind, RequestKind::UnlessPays { .. } | RequestKind::PayCosts { .. }))
        {
            assert!(answers < 20, "the payment gets no further: {request:?}");
            let answer = pay::pay(game, &request, None).expect("it can be paid");
            game.answer(request.id, request.player, answer).expect("the answer is taken");
            answers += 1;
        }
        answers
    };
    act(&mut game, ActionKind::ActivateAbility, "Black Lotus", Some(Color::White));
    act(&mut game, ActionKind::CastSpell, "White Knight", None);
    pay_all(&mut game);
    pass(&mut game);
    act(&mut game, ActionKind::CastSpell, "Mana Leak", None);
    pay_all(&mut game);
    pass(&mut game);
    pass(&mut game);
    assert!(pay_all(&mut game) > 0, "Mana Leak asks");
    assert!(tapped(&game, "Mox Ruby") && tapped(&game, "Mox Emerald"));
    assert!(game.state.stack.iter().any(|item| game.name(item.object) == "White Knight"), "Mana Leak was paid for");
}

/// White Knight's {W}{W}, with both Moxen spent on one activation of Prismite: {W} is in the pool, and only Farrelite Priest is
/// left, which would turn it into {W} without end. There is no way to pay, and the payment is given up.
#[test]
fn a_payment_only_a_converter_is_left_for_is_given_up() {
    let mut game = played(
        "\
[Bot1 Deck]
Farrelite Priest
Black Lotus
Black Lotus
Prismite
White Knight
Mox Ruby
Mox Emerald
Plains x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Black Lotus#1.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: White)
Bot1.Hand.Farrelite Priest.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Black Lotus.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: Red)
Bot1.Hand.Prismite.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Mox Ruby.Cast
Bot1.Hand.Mox Emerald.Cast
[T3 Bot1.Main1]
",
        "pay-converter-left",
    );
    act(&mut game, ActionKind::CastSpell, "White Knight", None);
    act(&mut game, ActionKind::ActivateAbility, "Prismite", Some(Color::White));
    for _ in 0..20 {
        let request = game.pending().cloned().expect("White Knight is not paid for");
        assert!(matches!(request.kind, RequestKind::PayCosts { .. }), "{request:?}");
        let Some(answer) = pay::pay(&game, &request, None) else {
            assert!(tapped(&game, "Mox Ruby") && tapped(&game, "Mox Emerald"), "Prismite was paid for first");
            return;
        };
        game.answer(request.id, request.player, answer).expect("the answer is taken");
    }
    panic!("the payment gets no further: {:?}", game.pending());
}

/// Casts `spell` as `cast_and_pay`, announcing `x` and answering each question that picks cards or permanents for its cost with
/// the first ones that may be chosen: whether the spell got onto the stack and was paid for.
fn cast_choosing(game: &mut Game, spell: &str, x: Option<u32>) -> bool {
    act(game, ActionKind::CastSpell, spell, None);
    for _ in 0..30 {
        let request = game.pending().cloned().expect("a request");
        let answer = match &request.kind {
            RequestKind::PayCosts { .. } => {
                let answer = pay::pay(game, &request, x).expect("pay answers the payment");
                assert!(!matches!(&answer, Answer::Act(a) if a.kind == ActionKind::CancelCasting), "the payment was cancelled");
                answer
            }
            RequestKind::Priority { .. } => return game.state.stack.iter().any(|item| game.name(item.object) == spell),
            _ => {
                let from = first_choices(game, &request);
                (0..=from.len())
                    .map(|n| Answer::Cards(from[..n].to_vec()))
                    .find(|answer| check_answer(game, &request, answer).is_ok())
                    .unwrap_or_else(|| panic!("no answer to {request:?}"))
            }
        };
        game.answer(request.id, request.player, answer).expect("the answer is taken");
    }
    false
}

/// Firecat Blitz's flashback is "{R}{R}, Sacrifice X Mountains" (CR 107.3a, 702.34a). With two Mountains, all its red mana, the
/// player is offered the cast, taps both for {R}{R} and sacrifices the same two for X of 2.
#[test]
fn a_flashback_that_sacrifices_what_made_its_mana_is_offered_and_paid() {
    let mut game = played(
        "\
[Bot1 Deck]
Black Lotus
Firecat Blitz
Mountain
Mountain
Memnite
Memnite
Memnite
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Mountain.Play
Bot1.Hand.Black Lotus.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: Red)
Bot1.Hand.Firecat Blitz.Cast(X: 1)
Bot1.Choose(Confirm X)
Bot1.Pass
Bot2.Pass
[T3 Bot1.Main1]
Bot1.Hand.Mountain.Play
",
        "pay-firecat-blitz-flashback",
    );
    assert!(cast_choosing(&mut game, "Firecat Blitz", Some(2)), "Firecat Blitz was not paid for");
    assert_eq!(game.state.stack.last().map(|item| item.x), Some(2), "X is the number announced");
    assert_eq!(on_battlefield(&game, "Mountain"), 0, "the Mountains that made the mana were sacrificed");
}

/// Battle Screech's flashback is "Tap three untapped white creatures you control" and no mana: with its own two Birds and Savannah
/// Lions, every land tapped or gone, the player is offered the cast and the three creatures pay for it.
#[test]
fn a_flashback_that_taps_creatures_is_offered_and_paid() {
    let mut game = played(
        "\
[Bot1 Deck]
Black Lotus
Black Lotus
Battle Screech
Savannah Lions
Plains
Memnite
Memnite
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Plains.Play
Bot1.Battlefield.Plains.Activate
Bot1.Hand.Savannah Lions.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Black Lotus#1.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.Black Lotus.Activate(Color: White)
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.Black Lotus.Activate(Color: White)
Bot1.Hand.Battle Screech.Cast
Bot1.Pass
Bot2.Pass
",
        "pay-battle-screech-flashback",
    );
    assert_eq!(on_battlefield(&game, "Bird Token"), 2, "the first Battle Screech resolved");
    assert!(cast_choosing(&mut game, "Battle Screech", None), "Battle Screech was not paid for");
    assert!(tapped(&game, "Savannah Lions") && tapped(&game, "Bird Token"), "the white creatures were tapped for it");
}

/// Jack-o'-Lantern's mana ability in the graveyard ("{1}, Exile this card from your graveyard: Add one mana of any color") is offered
/// while Shock is paid for, and the autotapper never spends the card by itself: it taps the Mountain where there is one, and gives the
/// cast up where only the Lantern has red.
#[test]
fn a_mana_ability_in_the_graveyard_is_not_spent_by_the_autotapper() {
    for (land, pays) in [("Mountain", true), ("Plains", false)] {
        let mut game = played(
            &format!(
                "\
[Bot1 Deck]
Jack-o'-Lantern
Thoughtseize
Swamp
{land}
Shock
Swamp x15

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Swamp.Play
Bot1.Battlefield.Swamp.Activate
Bot1.Hand.Thoughtseize.Cast(Bot1)
Bot1.Pass
Bot2.Pass
Bot1.Choose(Jack-o'-Lantern)
[T3 Bot1.Main1]
Bot1.Hand.{land}.Play
"
            ),
            "a_mana_ability_in_the_graveyard_is_not_spent_by_the_autotapper",
        );
        act(&mut game, ActionKind::CastSpell, "Shock", None);
        let mut lantern_offered = false;
        for _ in 0..20 {
            let request = game.pending().cloned().expect("a request");
            let answer = match &request.kind {
                RequestKind::PayCosts { options, .. } => {
                    lantern_offered |= options.iter().any(|o| o.source.is_some_and(|s| game.name(s) == "Jack-o'-Lantern"));
                    pay::pay(&game, &request, None).unwrap_or(Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::CancelCasting).expect("may be given up"))))
                }
                _ => break,
            };
            if let Answer::Act(a) = &answer {
                assert!(a.source.is_none_or(|s| game.name(s) != "Jack-o'-Lantern"), "{land}");
            }
            game.answer(request.id, request.player, answer).expect("the payment is taken");
        }
        assert!(lantern_offered, "{land}");
        assert_eq!(game.state.stack.len(), usize::from(pays), "{land}");
        assert_eq!(on_battlefield(&game, "Swamp"), 1);
        assert!(game.state.zone(Zone::graveyard(PlayerId(0))).iter().any(|&id| game.name(id) == "Jack-o'-Lantern"), "{land}");
    }
}
