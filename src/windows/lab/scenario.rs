//! Scripted disturbances on the three playground windows. Validate ownership
//! before moving, minimizing or closing any of the test windows.
use super::{Lab, Stage};
use crate::windows::{
    desktop::Snapshot,
    ui::{garden, step_label},
};
use alice_walk::{
    motion::{Alice, Gesture, Pose, Request, StepAction},
    world::Surface,
};
use std::fmt::Write;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

impl Lab {
    /// The launcher may be behind a maximized editor. Keep only the three
    /// temporary test cards immediately below the actor without taking focus.
    pub(super) fn prepare(&mut self, actor: HWND, cards: &[HWND]) {
        if !self.initial.is_empty()
            || cards.len() != 3
            || !cards.iter().all(|&h| garden::belongs(h))
        {
            return;
        }
        self.initial = cards.to_vec();
        for &card in cards.iter().chain(std::iter::once(&actor)) {
            unsafe {
                SetWindowPos(
                    card,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    }

    pub(super) fn check_climb(
        &mut self,
        alice: &Alice,
        snap: &Snapshot,
        garden: &[HWND],
        p: Pose,
        sec: f32,
    ) {
        // Stage this only with handles for our own test windows, never another app.
        if self.phase == Stage::WaitForClimb
            && p.act == Gesture::Climb
            && p.age > 0.26
            && garden.len() == 3
            && let Some(a) = alice.contact()
            && a.on == Surface::App(garden[2] as u64)
            && garden.iter().all(|h| garden::belongs(*h))
        {
            let target = garden[2];
            let cover = garden[1];
            self.goal = Some(target);
            let mut rect = windows_sys::Win32::Foundation::RECT::default();
            unsafe {
                // Close the unrelated postcard and place another one over the target.
                DestroyWindow(garden[0]);
                GetWindowRect(target, &mut rect);
                SetWindowPos(
                    cover,
                    HWND_TOP,
                    rect.left - 10,
                    rect.top - 18,
                    rect.right - rect.left + 20,
                    rect.bottom - rect.top + 18,
                    SWP_NOACTIVATE,
                );
            }
            self.log.push_str(
                "removed the unrelated window and covered the destination during ladder climb\n",
            );
            self.phase = Stage::CoveredTarget;
            self.save = true;
        }
        if self.phase == Stage::CoveredTarget
            && let Some(goal) = self.goal
        {
            if !snap
                .world
                .ledges()
                .iter()
                .any(|l| l.on == Surface::App(goal as u64))
            {
                self.obscured = true;
            }
            if p.act == Gesture::Fall {
                self.log.push_str("FAIL unexpected drop\n");
                self.phase = Stage::Failed;
            }
            if alice
                .anchor()
                .is_some_and(|pin| pin.on == Surface::App(goal as u64))
            {
                let obscured = self.obscured;
                let _ = writeln!(
                    &mut self.log,
                    "landed on SAME target; hidden by overlap={obscured}"
                );
                self.phase = Stage::ReachedTarget;
                self.stamp = sec;
                self.save = true;
            }
        }
    }

    pub(super) fn set_up_step(&mut self, alice: &mut Alice, snap: &Snapshot, p: Pose, sec: f32) {
        if self.phase == Stage::ReachedTarget
            && sec > self.stamp + 0.44
            && let Some(goal) = self.goal
            && garden::belongs(goal)
        {
            let mut r = windows_sys::Win32::Foundation::RECT::default();
            let work = snap.world.monitor(alice.screen_id()).work;
            unsafe {
                GetWindowRect(goal, &mut r);
                SetWindowPos(
                    goal,
                    HWND_TOP,
                    r.left - 73,
                    work.t.round() as i32,
                    r.right - r.left + 50,
                    r.bottom - r.top + 18,
                    SWP_NOACTIVATE,
                );
            }
            self.log
                .push_str("moved and resized target to display top\n");
            self.phase = Stage::AtCeiling;
        }
        if self.phase == Stage::AtCeiling && p.act == Gesture::Hang {
            alice.command(Request::Hang, &snap.world);
            self.base_x = alice.position().x;
            self.stamp = sec;
            self.phase = Stage::Traversing;
        }
        if self.phase == Stage::Traversing
            && sec > self.stamp + 1.03
            && let Some(goal) = self.goal
            && garden::belongs(goal)
        {
            let dx = (alice.position().x - self.base_x).abs();
            let _ = writeln!(
                &mut self.log,
                "top travel: {:?}, displacement={dx:.1} px, room for curl={:.0}",
                p.act, p.rail
            );
            // Put the two remaining postcards next to each other. The step is
            // one character high with the upper edge touching the ceiling.
            let work = snap.world.monitor(alice.screen_id()).work;
            let center = work.midpoint().x.round() as i32;
            let bw = (alice.height() * 2.75).min(work.width() * 0.39).round() as i32;
            let bh = (alice.height() * 1.90).min(work.height() * 0.42).round() as i32;
            let lower = self.initial[1];
            if garden::belongs(lower) {
                unsafe {
                    SetWindowPos(
                        lower,
                        HWND_TOP,
                        center - bw - 4,
                        (work.t + 1.15 * alice.height()).round() as i32,
                        bw,
                        bh,
                        SWP_NOACTIVATE,
                    );
                    SetWindowPos(
                        goal,
                        HWND_TOP,
                        center + 4,
                        work.t.round() as i32,
                        bw,
                        bh,
                        SWP_NOACTIVATE,
                    );
                }
                self.phase = Stage::AdjacentStep;
                self.stamp = sec;
            } else {
                self.phase = Stage::Failed;
            }
        }
    }

    pub(super) fn check_transfer(&mut self, alice: &mut Alice, snap: &Snapshot, p: Pose, sec: f32) {
        if self.phase == Stage::AdjacentStep
            && sec > self.stamp + 0.21
            && let Some(goal) = self.goal
        {
            let w = &snap.world;
            let lower = Surface::App(self.initial[1] as u64);
            if let Some(l) = w.ledges().iter().find(|l| l.on == lower && !l.hang) {
                alice.rest_on(*l, 0.79, Gesture::Idle, 2.);
                if alice
                    .step_up(w)
                    .is_some_and(|l| l.on == Surface::App(goal as u64) && l.hang)
                {
                    let action = StepAction::for_actor(alice, w);
                    let _ = writeln!(&mut self.log, "new action: {}", step_label(action));
                    alice.command(Request::Scramble, w);
                    self.phase = Stage::ClimbingStep;
                } else {
                    let ours = w
                        .ledges()
                        .iter()
                        .find(|l| l.on == Surface::App(goal as u64));
                    let _ = writeln!(
                        &mut self.log,
                        "FAIL no path to the upper handhold. visible={} eligible={} selected_any={}",
                        ours.is_some(),
                        ours.is_some_and(|g| g.climbable_from(*l)),
                        alice.step_up(w).is_some()
                    );
                    self.phase = Stage::Failed;
                }
            }
        }
        if self.phase == Stage::ClimbingStep
            && let Some(goal) = self.goal
        {
            if p.act == Gesture::Fall {
                self.log.push_str("FAIL lost the grip during transfer\n");
                self.phase = Stage::Failed;
            }
            if p.act == Gesture::Shimmy
                && alice
                    .anchor()
                    .is_some_and(|p| p.on == Surface::App(goal as u64) && p.hang)
            {
                self.base_x = alice.position().x;
                self.stamp = sec;
                self.phase = Stage::OnHandhold;
            }
        }
    }

    pub(super) fn check_release(&mut self, alice: &Alice, p: Pose, sec: f32) {
        if self.phase == Stage::OnHandhold
            && sec > self.stamp + 0.65
            && let Some(goal) = self.goal
            && garden::belongs(goal)
        {
            let dx = (alice.position().x - self.base_x).abs();
            let _ = writeln!(
                &mut self.log,
                "caught ceiling step, displacement={dx:.1} px"
            );
            if dx < alice.height() * 0.08 {
                self.log.push_str("FAIL missing lateral movement\n");
            }
            unsafe {
                ShowWindow(goal, SW_MINIMIZE);
            }
            self.log.push_str("minimized the actual handhold\n");
            self.phase = Stage::Minimized;
        }
        if self.phase == Stage::Minimized && p.act == Gesture::Fall {
            self.log.push_str("released missing handhold\n");
            self.phase = Stage::Falling;
        }
        if self.phase == Stage::Falling && alice.anchor().is_some() {
            self.log.push_str("landed safely; complete\n");
            self.phase = Stage::Done;
            self.stamp = sec;
        }
    }
}
