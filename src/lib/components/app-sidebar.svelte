<script lang="ts">
    import CalendarIcon from "@lucide/svelte/icons/calendar";
    import HouseIcon from "@lucide/svelte/icons/house";
    import InboxIcon from "@lucide/svelte/icons/inbox";
    import SearchIcon from "@lucide/svelte/icons/search";
    import SettingsIcon from "@lucide/svelte/icons/settings";
    import * as Sidebar from "$lib/components/ui/sidebar/index.js";
    import * as Kbd from "$lib/components/ui/kbd/index.js";
    import TeamSwitcher from "$lib/components/team-switcher.svelte";

    // import()
    import { type Pathname } from "$app/types";
    import { type LucideProps } from "@lucide/svelte";
    import { type Component } from "svelte";

    const items: { title: string; url: Pathname; icon: Component<LucideProps, object, "">; kbd: string; notifications: number }[] = [
        {
            title: "Script",
            url: "/script",
            icon: HouseIcon,
            kbd: "ctrl+b",
            notifications: 3,
        },
        {
            title: "Messages",
            url: "/messages",
            icon: InboxIcon,
            kbd: "ctrl+b",
            notifications: 7,
        },
        {
            title: "Reports",
            url: "/reports",
            icon: CalendarIcon,
            kbd: "ctrl+b",
            notifications: 2,
        },
        {
            title: "Context",
            url: "/context",
            icon: SearchIcon,
            kbd: "ctrl+b",
            notifications: 0,
        },
        {
            title: "Settings",
            url: "/settings",
            icon: SettingsIcon,
            kbd: "ctrl+b",
            notifications: 0,
        },
    ];

    const workspaces: { name: string; logo: null; plan: string }[] = [
        { name: "lol", logo: null, plan: "badass" },
        { name: "kiss my ass", logo: null, plan: "badass" },
    ];

    import { resolve } from "$app/paths";
</script>

<Sidebar.Root>
    <Sidebar.Header>
        <TeamSwitcher teams={workspaces} />
    </Sidebar.Header>
    <Sidebar.Content>
        <Sidebar.GroupContent>
            <Sidebar.Menu class="p-2">
                {#each items as item (item.title)}
                    <Sidebar.MenuItem>
                        <Sidebar.MenuButton>
                            {#snippet child({ props })}
                                <a href={resolve(item.url)} {...props}>
                                    <item.icon />
                                    <span>{item.title}</span>
                                    <Sidebar.MenuBadge>
                                        {#if item.notifications != 0}
                                            <Kbd.Root class="text-blue-500 bg-blue-100">{item.notifications}</Kbd.Root>
                                        {:else}
                                            <Kbd.Root>{item.kbd}</Kbd.Root>
                                        {/if}
                                    </Sidebar.MenuBadge>
                                </a>
                            {/snippet}
                        </Sidebar.MenuButton>
                    </Sidebar.MenuItem>
                {/each}
            </Sidebar.Menu>
        </Sidebar.GroupContent>
    </Sidebar.Content>
</Sidebar.Root>
